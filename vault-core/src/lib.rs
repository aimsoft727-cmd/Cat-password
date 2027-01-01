//! Offline, authenticated, versioned vault storage. No network access.
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{Aead, Payload},
    KeyInit, XChaCha20Poly1305, XNonce,
};
use fs2::FileExt;
use hmac::{Hmac, Mac};
use rand::{rngs::OsRng, seq::SliceRandom, Rng, RngCore};
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

const MAGIC: &[u8; 8] = b"CATVLT01";
const HEADER: usize = 8 + 16 + 24;
const MAX_FILE: usize = 16 * 1024 * 1024;
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("The vault is locked.")]
    Locked,
    #[error("Incorrect master password, or the vault has been changed.")]
    Auth,
    #[error("Unsupported or damaged vault format.")]
    Format,
    #[error("Vault already exists.")]
    Exists,
    #[error("Vault is already open in another process.")]
    Busy,
    #[error("A master passphrase must have at least 12 characters.")]
    WeakMaster,
    #[error("Invalid item: {0}")]
    Invalid(&'static str),
    #[error("Item not found.")]
    Missing,
    #[error("Vault exceeds the size limit.")]
    TooLarge,
    #[error("Could not access the local vault: {0}")]
    Io(#[from] std::io::Error),
    #[error("Could not encode the vault.")]
    Encoding,
    #[error("Encryption operation failed.")]
    Crypto,
}
type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Default, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub website: String,
    pub notes: String,
    #[serde(default)]
    pub totp: String,
    #[serde(default)]
    pub tags: String,
    #[serde(default)]
    pub public_key: String,
    pub category: String,
    pub favorite: bool,
    pub updated_at: u64,
}
#[derive(Clone, Serialize)]
pub struct Summary {
    pub id: String,
    pub title: String,
    pub username: String,
    pub category: String,
    pub favorite: bool,
    pub updated_at: u64,
    pub tags: String,
    pub has_totp: bool,
}
#[derive(Clone, Serialize)]
pub struct Detail {
    pub id: String,
    pub title: String,
    pub username: String,
    pub website: String,
    pub notes: String,
    pub category: String,
    pub favorite: bool,
    pub updated_at: u64,
    pub tags: String,
    pub public_key: String,
    pub has_totp: bool,
    pub has_secret: bool,
}
impl From<&Entry> for Summary {
    fn from(e: &Entry) -> Self {
        Self {
            id: e.id.clone(),
            title: e.title.clone(),
            username: e.username.clone(),
            category: e.category.clone(),
            favorite: e.favorite,
            updated_at: e.updated_at,
            tags: e.tags.clone(),
            has_totp: !e.totp.is_empty(),
        }
    }
}
impl From<&Entry> for Detail {
    fn from(e: &Entry) -> Self {
        Self {
            id: e.id.clone(),
            title: e.title.clone(),
            username: e.username.clone(),
            website: e.website.clone(),
            notes: e.notes.clone(),
            category: e.category.clone(),
            favorite: e.favorite,
            updated_at: e.updated_at,
            tags: e.tags.clone(),
            public_key: e.public_key.clone(),
            has_totp: !e.totp.is_empty(),
            has_secret: !e.password.is_empty(),
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
struct Vault {
    entries: Vec<Entry>,
}
struct Session {
    key: Zeroizing<[u8; 32]>,
    salt: [u8; 16],
    data: Vault,
    last_active: Instant,
}

pub struct VaultFile {
    path: PathBuf,
    _process_lock: File,
    session: Option<Session>,
}
#[derive(Serialize)]
pub struct Status {
    pub exists: bool,
    pub unlocked: bool,
    pub idle_seconds: u64,
}

fn derive(password: &str, salt: &[u8; 16]) -> Result<Zeroizing<[u8; 32]>> {
    // v1 header specifies Argon2id v19, 64 MiB, 3 iterations, single lane.
    let params = Params::new(64 * 1024, 3, 1, Some(32)).map_err(|_| Error::Crypto)?;
    let a = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    a.hash_password_into(password.as_bytes(), salt, &mut *key)
        .map_err(|_| Error::Crypto)?;
    Ok(key)
}
fn encode(session: &Session, data: &Vault) -> Result<Vec<u8>> {
    let mut nonce = [0u8; 24];
    OsRng.fill_bytes(&mut nonce);
    let mut header = Vec::with_capacity(HEADER);
    header.extend_from_slice(MAGIC);
    header.extend_from_slice(&session.salt);
    header.extend_from_slice(&nonce);
    let plain = Zeroizing::new(serde_json::to_vec(data).map_err(|_| Error::Encoding)?);
    if plain.len() + HEADER + 16 > MAX_FILE {
        return Err(Error::TooLarge);
    }
    let cipher = XChaCha20Poly1305::new_from_slice(&*session.key).map_err(|_| Error::Crypto)?;
    let encrypted = cipher
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: &plain,
                aad: &header,
            },
        )
        .map_err(|_| Error::Crypto)?;
    header.extend_from_slice(&encrypted);
    Ok(header)
}
fn decode(bytes: &[u8], password: &str) -> Result<Session> {
    if bytes.len() > MAX_FILE {
        return Err(Error::TooLarge);
    }
    if bytes.len() < HEADER + 16 || &bytes[..8] != MAGIC {
        return Err(Error::Format);
    }
    let salt: [u8; 16] = bytes[8..24].try_into().map_err(|_| Error::Format)?;
    let key = derive(password, &salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(&*key).map_err(|_| Error::Crypto)?;
    let plain = Zeroizing::new(
        cipher
            .decrypt(
                XNonce::from_slice(&bytes[24..HEADER]),
                Payload {
                    msg: &bytes[HEADER..],
                    aad: &bytes[..HEADER],
                },
            )
            .map_err(|_| Error::Auth)?,
    );
    let data = serde_json::from_slice(&plain).map_err(|_| Error::Format)?;
    Ok(Session {
        key,
        salt,
        data,
        last_active: Instant::now(),
    })
}
fn write_atomic(path: &Path, bytes: &[u8], initial: bool) -> Result<()> {
    let parent = path.parent().ok_or(Error::Invalid("vault path"))?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    if initial {
        file.persist_noclobber(path)
            .map_err(|e| Error::Io(e.error))?;
    } else {
        file.persist(path).map_err(|e| Error::Io(e.error))?;
    }
    // Once rename succeeds, the new vault is committed. Parent sync is best effort.
    #[cfg(unix)]
    {
        let _ = File::open(parent).and_then(|d| d.sync_all());
    }
    Ok(())
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

impl VaultFile {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let parent = path.parent().ok_or(Error::Invalid("vault path"))?;
        if !parent.exists() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                fs::DirBuilder::new()
                    .mode(0o700)
                    .recursive(true)
                    .create(parent)?;
            }
            #[cfg(not(unix))]
            fs::create_dir_all(parent)?;
        }
        let mut opts = OpenOptions::new();
        opts.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let lock = opts.open(path.with_extension("lock"))?;
        FileExt::try_lock_exclusive(&lock).map_err(|e| {
            if e.kind() == std::io::ErrorKind::WouldBlock {
                Error::Busy
            } else {
                Error::Io(e)
            }
        })?;
        Ok(Self {
            path,
            _process_lock: lock,
            session: None,
        })
    }
    pub fn status(&mut self) -> Result<Status> {
        self.expire();
        Ok(Status {
            exists: self.path.try_exists()?,
            unlocked: self.session.is_some(),
            idle_seconds: IDLE_TIMEOUT.as_secs(),
        })
    }
    pub fn create(&mut self, password: &str) -> Result<()> {
        if self.path.try_exists()? {
            return Err(Error::Exists);
        }
        if password.chars().count() < 12 {
            return Err(Error::WeakMaster);
        }
        let mut salt = [0u8; 16];
        OsRng.fill_bytes(&mut salt);
        let s = Session {
            key: derive(password, &salt)?,
            salt,
            data: Vault::default(),
            last_active: Instant::now(),
        };
        let bytes = encode(&s, &s.data)?;
        write_atomic(&self.path, &bytes, true)?;
        self.session = Some(s);
        Ok(())
    }
    pub fn unlock(&mut self, password: &str) -> Result<()> {
        self.lock();
        let mut bytes = Vec::new();
        File::open(&self.path)?
            .take((MAX_FILE + 1) as u64)
            .read_to_end(&mut bytes)?;
        self.session = Some(decode(&bytes, password)?);
        Ok(())
    }
    /// Verify the master passphrase against the authenticated file without
    /// replacing or destroying the existing unlocked session on failure.
    pub fn verify_master(&mut self, password: &str) -> Result<()> {
        self.current()?;
        let mut bytes = Vec::new();
        File::open(&self.path)?
            .take((MAX_FILE + 1) as u64)
            .read_to_end(&mut bytes)?;
        let _verified = decode(&bytes, password)?;
        Ok(())
    }
    pub fn lock(&mut self) {
        self.session = None;
    }
    pub fn expire(&mut self) -> bool {
        if self
            .session
            .as_ref()
            .is_some_and(|s| s.last_active.elapsed() >= IDLE_TIMEOUT)
        {
            self.lock();
            true
        } else {
            false
        }
    }
    pub fn touch(&mut self) -> Result<()> {
        self.current().map(|_| ())
    }
    fn current(&mut self) -> Result<&mut Session> {
        self.expire();
        let s = self.session.as_mut().ok_or(Error::Locked)?;
        s.last_active = Instant::now();
        Ok(s)
    }
    pub fn list(&mut self) -> Result<Vec<Summary>> {
        let s = self.current()?;
        let mut out: Vec<_> = s.data.entries.iter().map(Summary::from).collect();
        out.sort_by(|a, b| {
            a.title
                .to_lowercase()
                .cmp(&b.title.to_lowercase())
                .then(a.id.cmp(&b.id))
        });
        Ok(out)
    }
    fn entry(&mut self, id: &str) -> Result<&Entry> {
        self.current()?
            .data
            .entries
            .iter()
            .find(|e| e.id == id)
            .ok_or(Error::Missing)
    }
    pub fn detail(&mut self, id: &str) -> Result<Detail> {
        Ok(Detail::from(self.entry(id)?))
    }
    pub fn edit(&mut self, id: &str) -> Result<Entry> {
        Ok(self.entry(id)?.clone())
    }
    pub fn totp(&mut self, id: &str) -> Result<Code> {
        self.expire();
        let session = self.session.as_ref().ok_or(Error::Locked)?;
        let e = session
            .data
            .entries
            .iter()
            .find(|e| e.id == id)
            .ok_or(Error::Missing)?;
        totp_at(&e.totp, now())
    }
    pub fn report(&mut self) -> Result<SecurityReport> {
        let s = self.current()?;
        let entries = &s.data.entries;
        let logins: Vec<_> = entries
            .iter()
            .filter(|e| e.category == "Login" && !e.password.is_empty())
            .collect();
        let weak = logins
            .iter()
            .filter(|e| {
                e.password.chars().count() < 14
                    || ["password", "123456", "qwerty"]
                        .iter()
                        .any(|x| e.password.to_lowercase().contains(x))
            })
            .map(|e| Summary::from(*e))
            .collect();
        let reused = logins
            .iter()
            .filter(|e| {
                logins
                    .iter()
                    .any(|o| e.id != o.id && e.password == o.password)
            })
            .map(|e| Summary::from(*e))
            .collect();
        Ok(SecurityReport {
            count: entries.len(),
            weak,
            reused,
        })
    }
    pub fn backup(&mut self) -> Result<PathBuf> {
        let path = self.path.clone();
        self.current()?;
        let parent = path
            .parent()
            .ok_or(Error::Invalid("vault path"))?
            .join("backups");
        fs::create_dir_all(&parent)?;
        let mut suffix = [0u8; 8];
        OsRng.fill_bytes(&mut suffix);
        let hex: String = suffix.iter().map(|b| format!("{b:02x}")).collect();
        let target = parent.join(format!("cat-{}-{hex}.cat", now()));
        let mut bytes = Vec::new();
        File::open(&path)?
            .take((MAX_FILE + 1) as u64)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_FILE {
            return Err(Error::TooLarge);
        }
        write_atomic(&target, &bytes, true)?;
        Ok(target)
    }
    pub fn secret(&mut self, id: &str, field: &str) -> Result<Zeroizing<String>> {
        let e = self.entry(id)?;
        match field {
            "password" => Ok(Zeroizing::new(e.password.clone())),
            "username" => Ok(Zeroizing::new(e.username.clone())),
            "public_key" if e.category == "SSH key" && !e.public_key.is_empty() => {
                Ok(Zeroizing::new(e.public_key.clone()))
            }
            _ => Err(Error::Invalid("copy field")),
        }
    }
    pub fn save(&mut self, mut item: Entry) -> Result<String> {
        item.title = item.title.trim().to_owned();
        if item.title.is_empty() || item.title.len() > 256 {
            return Err(Error::Invalid("title"));
        }
        if item.username.len() > 4096
            || item.password.len() > 65536
            || item.website.len() > 4096
            || item.notes.len() > 65536
            || item.public_key.len() > 65536
            || item.tags.len() > 2048
            || item.totp.len() > 1024
        {
            return Err(Error::Invalid("field too long"));
        }
        if ![
            "Login",
            "Secure note",
            "API credential",
            "SSH key",
            "Credit card",
            "Identity",
            "Wi-Fi",
            "Software license",
            "Other",
        ]
        .contains(&item.category.as_str())
        {
            return Err(Error::Invalid("category"));
        }
        if !item.totp.trim().is_empty() {
            totp_at(&item.totp, now())?;
        }
        let path = self.path.clone();
        let s = self.current()?;
        let mut next = s.data.clone();
        if item.id.is_empty() {
            let mut random = [0u8; 16];
            OsRng.fill_bytes(&mut random);
            item.id = random.iter().map(|b| format!("{b:02x}")).collect();
        } else if !next.entries.iter().any(|e| e.id == item.id) {
            return Err(Error::Missing);
        }
        item.updated_at = now();
        let id = item.id.clone();
        if let Some(slot) = next.entries.iter_mut().find(|e| e.id == id) {
            *slot = item;
        } else {
            next.entries.push(item);
        }
        write_atomic(&path, &encode(s, &next)?, false)?;
        s.data = next;
        Ok(id)
    }
    pub fn delete(&mut self, id: &str) -> Result<()> {
        let path = self.path.clone();
        let s = self.current()?;
        let mut next = s.data.clone();
        let before = next.entries.len();
        next.entries.retain(|e| e.id != id);
        if before == next.entries.len() {
            return Err(Error::Missing);
        }
        write_atomic(&path, &encode(s, &next)?, false)?;
        s.data = next;
        Ok(())
    }
    pub fn favorite(&mut self, id: &str, value: bool) -> Result<()> {
        let mut e = self.entry(id)?.clone();
        e.favorite = value;
        self.save(e).map(|_| ())
    }
}

#[derive(Serialize)]
pub struct SecurityReport {
    pub count: usize,
    pub weak: Vec<Summary>,
    pub reused: Vec<Summary>,
}
#[derive(Serialize)]
pub struct Code {
    pub code: String,
    pub remaining: u64,
}
/// RFC 6238 standard 30-second, 6-digit TOTP using a Base32 secret.
pub fn totp_at(secret: &str, unix_seconds: u64) -> Result<Code> {
    let normalized = Zeroizing::new(
        secret
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '=')
            .collect::<String>()
            .to_ascii_uppercase(),
    );
    let key = Zeroizing::new(
        data_encoding::BASE32_NOPAD
            .decode(normalized.as_bytes())
            .map_err(|_| Error::Invalid("TOTP Base32 secret"))?,
    );
    if key.len() < 10 {
        return Err(Error::Invalid("TOTP secret is too short"));
    }
    let counter = (unix_seconds / 30).to_be_bytes();
    let mut mac = <Hmac<Sha1> as Mac>::new_from_slice(&key).map_err(|_| Error::Crypto)?;
    mac.update(&counter);
    let output = mac.finalize().into_bytes();
    let offset = (output[19] & 0x0f) as usize;
    let number = u32::from_be_bytes(
        output[offset..offset + 4]
            .try_into()
            .map_err(|_| Error::Crypto)?,
    ) & 0x7fffffff;
    Ok(Code {
        code: format!("{:06}", number % 1_000_000),
        remaining: 30 - unix_seconds % 30,
    })
}

/// OS RNG, guarantees one character from each chosen class, then shuffles.
pub fn generate_password(length: usize, symbols: bool) -> Result<Zeroizing<String>> {
    if !(12..=128).contains(&length) {
        return Err(Error::Invalid("password length"));
    }
    let classes: Vec<&[u8]> = if symbols {
        vec![
            b"abcdefghijkmnopqrstuvwxyz",
            b"ABCDEFGHJKLMNPQRSTUVWXYZ",
            b"23456789",
            b"!@#$%^&*_-+=?",
        ]
    } else {
        vec![
            b"abcdefghijkmnopqrstuvwxyz",
            b"ABCDEFGHJKLMNPQRSTUVWXYZ",
            b"23456789",
        ]
    };
    let pool: Vec<u8> = classes.concat();
    let mut rng = OsRng;
    let mut out = Zeroizing::new(Vec::with_capacity(length));
    for c in classes {
        out.push(c[rng.gen_range(0..c.len())]);
    }
    while out.len() < length {
        out.push(pool[rng.gen_range(0..pool.len())]);
    }
    out.shuffle(&mut rng);
    Ok(Zeroizing::new(
        String::from_utf8(out.to_vec()).map_err(|_| Error::Encoding)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    const PASS: &str = "sample-only long passphrase";
    fn item() -> Entry {
        let mut e = Entry::default();
        e.title = "Sample Account".into();
        e.username = "demo@example.invalid".into();
        e.password = "fake-secret-do-not-use".into();
        e.category = "Login".into();
        e
    }
    #[test]
    fn lifecycle_roundtrip_and_no_plaintext() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.cat");
        let mut f = VaultFile::open(&path).unwrap();
        assert!(!f.status().unwrap().exists);
        assert!(matches!(f.create("short"), Err(Error::WeakMaster)));
        f.create(PASS).unwrap();
        let id = f.save(item()).unwrap();
        assert_eq!(f.list().unwrap().len(), 1);
        assert_eq!(f.detail(&id).unwrap().title, "Sample Account");
        let raw = fs::read(&path).unwrap();
        for secret in [
            "fake-secret-do-not-use",
            "Sample Account",
            "demo@example.invalid",
            PASS,
        ] {
            assert!(!raw.windows(secret.len()).any(|w| w == secret.as_bytes()));
        }
        f.lock();
        assert!(matches!(f.list(), Err(Error::Locked)));
        assert!(matches!(f.unlock("wrong password"), Err(Error::Auth)));
        f.unlock(PASS).unwrap();
        assert_eq!(
            f.secret(&id, "password").unwrap().as_str(),
            "fake-secret-do-not-use"
        );
        f.favorite(&id, true).unwrap();
        assert!(f.list().unwrap()[0].favorite);
        f.delete(&id).unwrap();
        drop(f);
        let mut f = VaultFile::open(&path).unwrap();
        f.unlock(PASS).unwrap();
        assert!(f.list().unwrap().is_empty());
    }
    #[test]
    fn tamper_detection_and_instance_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.cat");
        let mut f = VaultFile::open(&path).unwrap();
        f.create(PASS).unwrap();
        assert!(matches!(VaultFile::open(&path), Err(Error::Busy)));
        assert!(matches!(f.create(PASS), Err(Error::Exists)));
        let mut raw = fs::read(&path).unwrap();
        let n = raw.len() - 1;
        raw[n] ^= 1;
        fs::write(&path, raw).unwrap();
        f.lock();
        assert!(matches!(f.unlock(PASS), Err(Error::Auth)));
    }
    #[test]
    fn idle_and_generator() {
        let dir = tempfile::tempdir().unwrap();
        let mut f = VaultFile::open(dir.path().join("v.cat")).unwrap();
        f.create(PASS).unwrap();
        f.session.as_mut().unwrap().last_active = Instant::now() - IDLE_TIMEOUT;
        assert!(f.expire());
        assert!(matches!(f.touch(), Err(Error::Locked)));
        for _ in 0..50 {
            let p = generate_password(24, true).unwrap();
            assert_eq!(p.len(), 24);
            assert!(p.chars().any(|c| c.is_ascii_lowercase()));
            assert!(p.chars().any(|c| c.is_ascii_uppercase()));
            assert!(p.chars().any(|c| c.is_ascii_digit()));
            assert!(p.chars().any(|c| !c.is_ascii_alphanumeric()));
        }
        assert!(generate_password(3, true).is_err());
    }
    #[test]
    fn backup_and_security_report() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v.cat");
        let mut f = VaultFile::open(&path).unwrap();
        f.create(PASS).unwrap();
        let mut a = item();
        a.password = "weak".into();
        f.save(a).unwrap();
        let mut b = item();
        b.password = "weak".into();
        b.title = "Second".into();
        f.save(b).unwrap();
        let report = f.report().unwrap();
        assert_eq!(report.count, 2);
        assert_eq!(report.reused.len(), 2);
        assert_eq!(report.weak.len(), 2);
        let b = f.backup().unwrap();
        assert_eq!(fs::read(&b).unwrap(), fs::read(&path).unwrap());
        let mut restore = VaultFile::open(b).unwrap();
        restore.unlock(PASS).unwrap();
        assert_eq!(restore.list().unwrap().len(), 2);
    }
    #[test]
    fn standard_totp_vector() {
        // RFC 6238 Appendix B: SHA-1 vector at t=59; compare last six digits.
        assert_eq!(
            totp_at("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ", 59)
                .unwrap()
                .code,
            "287082"
        );
        assert!(totp_at("bad", 59).is_err());
    }
    #[test]
    fn international_entries_and_invalid_edit_are_lossless() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v.cat");
        let mut f = VaultFile::open(&path).unwrap();
        f.create(PASS).unwrap();
        let kinds = [
            "Login",
            "API credential",
            "SSH key",
            "Secure note",
            "Credit card",
            "Identity",
            "Wi-Fi",
            "Software license",
            "Other",
        ];
        for kind in kinds {
            let mut e = item();
            e.title = format!("測試 – العربية – 🌿 {kind}");
            e.category = kind.into();
            e.notes = "日本語のテスト\n繁體中文\nمرحبا".into();
            e.password = "dummy\nsecret\tvalue".into();
            if kind == "Login" {
                e.totp = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".into();
            }
            let id = f.save(e).unwrap();
            let mut edit = f.edit(&id).unwrap();
            edit.totp = "invalid!".into();
            assert!(f.save(edit).is_err());
            assert_eq!(
                f.secret(&id, "password").unwrap().as_str(),
                "dummy\nsecret\tvalue"
            );
        }
        f.lock();
        f.unlock(PASS).unwrap();
        assert_eq!(f.list().unwrap().len(), kinds.len());
        assert!(f.list().unwrap().iter().all(|s| s.title.contains("測試")));
    }
    #[test]
    fn reauthentication_preserves_open_session() {
        let dir = tempfile::tempdir().unwrap();
        let mut v = VaultFile::open(dir.path().join("v.cat")).unwrap();
        v.create(PASS).unwrap();
        v.save(item()).unwrap();
        assert!(matches!(
            v.verify_master("wrong passphrase"),
            Err(Error::Auth)
        ));
        assert_eq!(v.list().unwrap().len(), 1);
        v.verify_master(PASS).unwrap();
        v.lock();
        assert!(matches!(v.verify_master(PASS), Err(Error::Locked)));
    }
    #[test]
    fn verification_summary_and_ssh_public_copy_are_narrow() {
        let dir = tempfile::tempdir().unwrap();
        let mut v = VaultFile::open(dir.path().join("v.cat")).unwrap();
        v.create(PASS).unwrap();
        let mut login = item();
        login.totp = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".into();
        let login_id = v.save(login).unwrap();
        let mut key = item();
        key.category = "SSH key".into();
        key.password = "fake private key".into();
        key.public_key = "ssh-ed25519 FAKE-PUBLIC-ONLY".into();
        let key_id = v.save(key).unwrap();
        let list = v.list().unwrap();
        assert!(list.iter().find(|s| s.id == login_id).unwrap().has_totp);
        assert!(!list.iter().find(|s| s.id == key_id).unwrap().has_totp);
        let serialized = serde_json::to_string(&list).unwrap();
        assert!(
            !serialized.contains("GEZDGNBV")
                && !serialized.contains("fake private key")
                && !serialized.contains("FAKE-PUBLIC-ONLY")
        );
        assert_eq!(
            v.secret(&key_id, "public_key").unwrap().as_str(),
            "ssh-ed25519 FAKE-PUBLIC-ONLY"
        );
        assert!(v.secret(&login_id, "public_key").is_err());
        let mut edit = v.edit(&login_id).unwrap();
        edit.totp.clear();
        v.save(edit).unwrap();
        assert!(
            !v.list()
                .unwrap()
                .iter()
                .find(|s| s.id == login_id)
                .unwrap()
                .has_totp
        );
        v.lock();
        assert!(matches!(
            v.secret(&key_id, "public_key"),
            Err(Error::Locked)
        ));
    }
    #[test]
    fn changing_entries_uses_new_nonce() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v.cat");
        let mut f = VaultFile::open(&path).unwrap();
        f.create(PASS).unwrap();
        let before = fs::read(&path).unwrap();
        f.save(item()).unwrap();
        let after = fs::read(&path).unwrap();
        assert_eq!(&before[..24], &after[..24]);
        assert_ne!(&before[24..HEADER], &after[24..HEADER]);
    }
}
