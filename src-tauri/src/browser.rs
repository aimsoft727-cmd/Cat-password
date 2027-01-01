//! Opt-in one-shot native messaging bridge. A browser request never releases,
//! updates or stores a credential without a fresh desktop approval.
use cat_vault::{Entry, VaultFile};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::os::unix::{
    fs::{FileTypeExt, PermissionsExt},
    net::{UnixListener, UnixStream},
};
use std::{
    fs,
    io::{Read, Write},
    path::PathBuf,
    sync::{mpsc, Arc, Mutex},
    time::{Duration, Instant},
};
use zeroize::{Zeroize, Zeroizing};
const EXTENSION: &str = "chrome-extension://fpjcomemckkadkmmicbimeljmjklgkbh/";
const HOST: &str = "com.catpassword.desktop";
const MAX: usize = 128 * 1024;
const TIMEOUT: Duration = Duration::from_secs(60);
#[derive(Deserialize, Zeroize)]
#[zeroize(drop)]
struct Request {
    action: String,
    origin: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    password: String,
}
#[derive(Serialize)]
pub struct Candidate {
    id: String,
    title: String,
    username: String,
}
#[derive(Serialize)]
pub struct Review {
    id: u64,
    action: String,
    origin: String,
    username: String,
    candidates: Vec<Candidate>,
}
struct Pending {
    id: u64,
    request: Request,
    created: Instant,
    result: mpsc::SyncSender<Zeroizing<Vec<u8>>>,
}
#[derive(Default)]
pub struct BrowserBridge {
    pending: Arc<Mutex<Option<Pending>>>,
    next: Arc<std::sync::atomic::AtomicU64>,
    enabled: Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
    socket_path: Option<PathBuf>,
}
fn error(s: &str) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(serde_json::to_vec(&json!({"error":s})).unwrap_or_default())
}
fn origin(v: &str) -> Option<String> {
    let u = url::Url::parse(v).ok()?;
    if u.scheme() != "https" || u.username() != "" || u.password().is_some() || u.host().is_none() {
        return None;
    }
    Some(u.origin().ascii_serialization())
}
fn endpoint() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or("Missing home")?;
    Ok(PathBuf::from(home).join("Library/Application Support/com.catpassword.desktop/b.sock"))
}
fn frame_read(r: &mut impl Read) -> std::io::Result<Zeroizing<Vec<u8>>> {
    let mut len = [0; 4];
    r.read_exact(&mut len)?;
    let n = u32::from_ne_bytes(len) as usize;
    if n == 0 || n > MAX {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Invalid message",
        ));
    }
    let mut b = Zeroizing::new(vec![0; n]);
    r.read_exact(&mut b)?;
    Ok(b)
}
fn frame_write(w: &mut impl Write, b: &[u8]) -> std::io::Result<()> {
    if b.len() > MAX {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Response too large",
        ));
    }
    w.write_all(&(b.len() as u32).to_ne_bytes())?;
    w.write_all(b)?;
    w.flush()
}
fn request_valid(r: &Request) -> bool {
    origin(&r.origin).as_deref() == Some(r.origin.as_str())
        && r.username.len() <= 4096
        && r.password.len() <= 65536
        && match r.action.as_str() {
            "fill" => r.username.is_empty() && r.password.is_empty(),
            "save" => !r.password.is_empty(),
            _ => false,
        }
}
fn matching(
    vault: &mut VaultFile,
    site: &str,
    require_password: bool,
) -> Result<Vec<Candidate>, String> {
    let entries = vault.list().map_err(|e| e.to_string())?;
    Ok(entries
        .into_iter()
        .filter(|e| e.category == "Login")
        .filter_map(|e| {
            let detail = vault.detail(&e.id).ok()?;
            if origin(&detail.website).as_deref() == Some(site)
                && (!require_password || detail.has_secret)
            {
                Some(Candidate {
                    id: e.id,
                    title: e.title,
                    username: e.username,
                })
            } else {
                None
            }
        })
        .collect())
}
impl BrowserBridge {
    // Start only after user opts in. Existing vault process lock ensures
    // at most one legitimate desktop owns this directory.
    pub fn start(&mut self, vault: Arc<Mutex<VaultFile>>) -> Result<(), String> {
        self.start_at(vault, endpoint()?)
    }
    fn start_at(&mut self, vault: Arc<Mutex<VaultFile>>, path: PathBuf) -> Result<(), String> {
        if self.enabled.load(std::sync::atomic::Ordering::Acquire) {
            return Ok(());
        }
        let parent = path.parent().ok_or("Invalid bridge path")?;
        let meta = fs::symlink_metadata(parent).map_err(|e| e.to_string())?;
        if !meta.is_dir() || meta.file_type().is_symlink() || meta.permissions().mode() & 0o077 != 0
        {
            return Err("Browser bridge requires private vault directory permissions.".into());
        }
        if let Ok(meta) = fs::symlink_metadata(&path) {
            if !meta.file_type().is_socket() {
                return Err("Unexpected browser bridge path.".into());
            }
            fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        let listener = UnixListener::bind(&path).map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
        self.socket_path = Some(path);
        let pending = self.pending.clone();
        let next = self.next.clone();
        let enabled = self.enabled.clone();
        enabled.store(true, std::sync::atomic::Ordering::Release);
        self.thread = Some(std::thread::spawn(move || {
            while enabled.load(std::sync::atomic::Ordering::Acquire) {
                let stream = match listener.accept() {
                    Ok((stream, _)) => stream,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(50));
                        continue;
                    }
                    Err(_) => break,
                };
                {
                    let mut stream = stream;
                    if stream.set_nonblocking(false).is_err()
                        || stream
                            .set_read_timeout(Some(Duration::from_secs(2)))
                            .is_err()
                        || stream
                            .set_write_timeout(Some(Duration::from_secs(2)))
                            .is_err()
                    {
                        continue;
                    }
                    let req = frame_read(&mut stream)
                        .ok()
                        .and_then(|b| serde_json::from_slice::<Request>(&b).ok());
                    let response = match req {
                        Some(req) if request_valid(&req) => {
                            if !vault
                                .try_lock()
                                .ok()
                                .and_then(|mut v| v.status().ok())
                                .is_some_and(|s| s.unlocked)
                            {
                                error("Unlock Cat Password first.")
                            } else {
                                let (tx, rx) = mpsc::sync_channel(1);
                                let id =
                                    next.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                                if let Ok(mut p) = pending.lock() {
                                    if enabled.load(std::sync::atomic::Ordering::Acquire) {
                                        *p = Some(Pending {
                                            id,
                                            request: req,
                                            created: Instant::now(),
                                            result: tx,
                                        })
                                    } else {
                                        let _ = tx.send(error("Disabled."));
                                    }
                                } else {
                                    let _ = tx.send(error("Unavailable."));
                                }
                                let resp = rx
                                    .recv_timeout(TIMEOUT)
                                    .unwrap_or_else(|_| error("Approval expired."));
                                if let Ok(mut p) = pending.lock() {
                                    if p.as_ref().is_some_and(|x| x.id == id) {
                                        *p = None
                                    }
                                }
                                resp
                            }
                        }
                        _ => error("Invalid request."),
                    };
                    let _ = frame_write(&mut stream, &response);
                }
            }
        }));
        Ok(())
    }
    pub fn review(&self, v: &mut VaultFile) -> Result<Option<Review>, String> {
        if !v.status().map_err(|e| e.to_string())?.unlocked {
            self.cancel();
            return Ok(None);
        }
        let p = self
            .pending
            .lock()
            .map_err(|_| "Browser review unavailable")?;
        let Some(p) = p.as_ref() else { return Ok(None) };
        if p.created.elapsed() >= TIMEOUT {
            return Ok(None);
        }
        // Only return/display matching records when user explicitly opens review (not every poll).
        let mut candidates = matching(v, &p.request.origin, p.request.action == "fill")?;
        if p.request.action == "save" {
            candidates.retain(|c| c.username == p.request.username);
        }
        Ok(Some(Review {
            id: p.id,
            action: p.request.action.clone(),
            origin: p.request.origin.clone(),
            username: p.request.username.clone(),
            candidates,
        }))
    }
    pub fn stop(&mut self) {
        self.enabled
            .store(false, std::sync::atomic::Ordering::Release);
        self.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        if let Some(path) = self.socket_path.take() {
            if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_socket()) {
                let _ = fs::remove_file(path);
            }
        }
    }
    pub fn enabled(&self) -> bool {
        self.enabled.load(std::sync::atomic::Ordering::Acquire)
    }
    pub fn pending_id(&self) -> Option<u64> {
        self.pending.lock().ok().and_then(|p| {
            p.as_ref()
                .filter(|x| x.created.elapsed() < TIMEOUT)
                .map(|x| x.id)
        })
    }
    pub fn decline(&self, id: u64) {
        if let Ok(mut p) = self.pending.lock() {
            if p.as_ref().is_some_and(|x| x.id == id) {
                if let Some(old) = p.take() {
                    let _ = old.result.send(error("Declined."));
                }
            }
        }
    }
    pub fn cancel(&self) {
        if let Ok(mut p) = self.pending.lock() {
            if let Some(p) = p.take() {
                let _ = p.result.send(error("Declined."));
            }
        }
    }
    pub fn approve(
        &self,
        v: &mut VaultFile,
        id: u64,
        selected: Option<String>,
    ) -> Result<(), String> {
        let mut guard = self
            .pending
            .lock()
            .map_err(|_| "Browser review unavailable")?;
        if !guard
            .as_ref()
            .is_some_and(|p| p.id == id && p.created.elapsed() < TIMEOUT)
        {
            return Err("Approval expired.".into());
        }
        let p = guard.take().ok_or("Approval expired.")?;
        let result = (|| -> Result<Zeroizing<Vec<u8>>, String> {
            if !v.status().map_err(|e| e.to_string())?.unlocked {
                return Err("Vault locked.".into());
            }
            let r = &p.request;
            if r.action == "fill" {
                let id = selected.ok_or("Select matching login.")?;
                let e = v.edit(&id).map_err(|e| e.to_string())?;
                if e.category != "Login"
                    || origin(&e.website).as_deref() != Some(r.origin.as_str())
                    || e.password.is_empty()
                {
                    return Err("Website mismatch.".into());
                }
                #[derive(Serialize)]
                struct Fill<'a> {
                    username: &'a str,
                    password: &'a str,
                    origin: &'a str,
                }
                Ok(Zeroizing::new(
                    serde_json::to_vec(&Fill {
                        username: &e.username,
                        password: &e.password,
                        origin: &r.origin,
                    })
                    .map_err(|_| "Cannot encode response")?,
                ))
            } else {
                if let Some(id) = selected {
                    // Update only an explicitly selected existing Login with the exact same origin
                    // and username. Preserve its title, notes, TOTP, tags, favorite and metadata.
                    let mut entry = v.edit(&id).map_err(|e| e.to_string())?;
                    if entry.category != "Login"
                        || origin(&entry.website).as_deref() != Some(r.origin.as_str())
                        || entry.username != r.username
                    {
                        return Err("Website or account mismatch.".into());
                    }
                    entry.password.zeroize();
                    entry.password = r.password.clone();
                    v.save(entry).map_err(|e| e.to_string())?;
                } else {
                    let duplicate = matching(v, &r.origin, false)?
                        .iter()
                        .any(|e| e.username == r.username);
                    if duplicate {
                        return Err(
                            "A matching login already exists. Select it explicitly to update."
                                .into(),
                        );
                    }
                    let mut entry = Entry::default();
                    entry.title = r
                        .origin
                        .strip_prefix("https://")
                        .unwrap_or(&r.origin)
                        .to_string();
                    entry.username = r.username.clone();
                    entry.password = r.password.clone();
                    entry.website = r.origin.clone();
                    entry.category = "Login".into();
                    v.save(entry).map_err(|e| e.to_string())?;
                }
                Ok(Zeroizing::new(b"{\"saved\":true}".to_vec()))
            }
        })();
        match result {
            Ok(b) => {
                let _ = p.result.send(b);
                Ok(())
            }
            Err(e) => {
                let _ = p.result.send(error(&e));
                Err(e)
            }
        }
    }
}
pub fn register_host() -> Result<(), String> {
    let home = std::env::var_os("HOME").ok_or("Missing home")?;
    let path =
        PathBuf::from(home).join("Library/Application Support/Google/Chrome/NativeMessagingHosts");
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let value = json!({"name":HOST,"description":"Cat Password local browser companion","path":exe,"type":"stdio","allowed_origins":[EXTENSION]});
    // Never overwrite any existing manifest (including symlinks) without explicit removal.
    let file = path.join(format!("{HOST}.json"));
    if file.exists() {
        let meta = fs::symlink_metadata(&file).map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 4096 {
            return Err("Unexpected existing native host manifest.".into());
        }
        let current: Value =
            serde_json::from_reader(fs::File::open(&file).map_err(|e| e.to_string())?)
                .map_err(|_| "Invalid existing native host manifest.")?;
        if current == value {
            return Ok(());
        }
        return Err(
            "Existing native host manifest differs. Remove it only after checking its path.".into(),
        );
    }
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut f, &value).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())?;
    Ok(())
}
pub fn host_if_requested() -> bool {
    let Some(arg) = std::env::args().nth(1) else {
        return false;
    };
    if !arg.starts_with("chrome-extension://") {
        return false;
    }
    if arg != EXTENSION {
        return true;
    }
    let mut input = std::io::stdin().lock();
    let mut out = std::io::stdout().lock();
    let resp = (|| -> Result<Zeroizing<Vec<u8>>, String> {
        let b = frame_read(&mut input).map_err(|_| "Invalid request")?;
        let path = endpoint()?;
        let mut socket = UnixStream::connect(path)
            .map_err(|_| "Open Cat Password and enable browser companion.")?;
        socket
            .set_read_timeout(Some(TIMEOUT + Duration::from_secs(5)))
            .map_err(|e| e.to_string())?;
        socket
            .set_write_timeout(Some(Duration::from_secs(2)))
            .map_err(|e| e.to_string())?;
        frame_write(&mut socket, &b).map_err(|_| "Browser connection ended.")?;
        frame_read(&mut socket).map_err(|_| "Browser connection ended.".into())
    })();
    let _ = frame_write(&mut out, &resp.unwrap_or_else(|e| error(&e)));
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sites() {
        assert_eq!(
            origin("https://example.test:444/path").as_deref(),
            Some("https://example.test:444")
        );
        assert!(origin("http://example.test").is_none());
        assert!(origin("https://user@example.test").is_none());
        assert!(!request_valid(&Request {
            action: "fill".into(),
            origin: "https://example.test/path".into(),
            username: String::new(),
            password: String::new()
        }));
    }
    #[test]
    fn framing() {
        let mut b = Vec::new();
        frame_write(&mut b, b"abc").unwrap();
        assert_eq!(frame_read(&mut &b[..]).unwrap().as_slice(), b"abc");
        assert!(frame_read(&mut &[0, 0, 0, 0][..]).is_err());
    }
    #[test]
    fn actual_local_socket_roundtrip() {
        let dir = PathBuf::from("/tmp").join(format!(
            "cat-socket-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut v = VaultFile::open(dir.join("vault.cat")).unwrap();
        v.create("dummy master passphrase").unwrap();
        let mut e = Entry::default();
        e.title = "Fixture".into();
        e.username = "fixture user".into();
        e.password = "dummy socket password".into();
        e.website = "https://example.test".into();
        e.category = "Login".into();
        let entry = v.save(e).unwrap();
        let v = Arc::new(Mutex::new(v));
        let path = dir.join("b.sock");
        let mut bridge = BrowserBridge::default();
        bridge.start_at(v.clone(), path.clone()).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let mut client = UnixStream::connect(&path).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        frame_write(
            &mut client,
            br#"{"action":"fill","origin":"https://example.test"}"#,
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while bridge.pending_id().is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(15));
        }
        let id = bridge.pending_id().expect("request received");
        let review = bridge.review(&mut v.lock().unwrap()).unwrap().unwrap();
        assert_eq!(review.candidates.len(), 1);
        bridge
            .approve(&mut v.lock().unwrap(), id, Some(entry))
            .unwrap();
        let response = frame_read(&mut client).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&response).unwrap()["password"],
            "dummy socket password"
        );
        v.lock().unwrap().lock();
        let mut second = UnixStream::connect(&path).unwrap();
        second
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        frame_write(
            &mut second,
            br#"{"action":"fill","origin":"https://example.test"}"#,
        )
        .unwrap();
        assert!(
            serde_json::from_slice::<Value>(&frame_read(&mut second).unwrap()).unwrap()["error"]
                .is_string()
        );
        bridge.stop();
        assert!(!path.exists());
        drop(v);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn approval_boundary() {
        let dir = std::env::temp_dir().join(format!(
            "cat-browser-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut v = VaultFile::open(dir.join("vault.cat")).unwrap();
        v.create("dummy master passphrase").unwrap();
        let mut e = Entry::default();
        e.title = "Fixture".into();
        e.username = "fake user".into();
        e.password = "fake password".into();
        e.website = "https://example.test/path".into();
        e.category = "Login".into();
        let entry = v.save(e).unwrap();
        let bridge = BrowserBridge::default();
        let request = |id, action: &str, site: &str, user: &str, password: &str| {
            let (tx, rx) = mpsc::sync_channel(1);
            *bridge.pending.lock().unwrap() = Some(Pending {
                id,
                request: Request {
                    action: action.into(),
                    origin: site.into(),
                    username: user.into(),
                    password: password.into(),
                },
                created: Instant::now(),
                result: tx,
            });
            rx
        };
        let rx = request(1, "fill", "https://wrong.test", "", "");
        assert!(bridge
            .review(&mut v)
            .unwrap()
            .unwrap()
            .candidates
            .is_empty());
        assert!(rx.try_recv().is_err());
        assert!(bridge.approve(&mut v, 1, Some(entry.clone())).is_err());
        assert!(serde_json::from_slice::<Value>(&rx.recv().unwrap()).unwrap()["error"].is_string());
        let rx = request(2, "fill", "https://example.test", "", "");
        let review = bridge.review(&mut v).unwrap().unwrap();
        assert_eq!(review.candidates.len(), 1);
        let meta = serde_json::to_string(&review).unwrap();
        assert!(!meta.contains("fake password"));
        assert!(bridge.approve(&mut v, 99, Some(entry.clone())).is_err());
        assert!(rx.try_recv().is_err());
        bridge.approve(&mut v, 2, Some(entry.clone())).unwrap();
        let data = serde_json::from_slice::<Value>(&rx.recv().unwrap()).unwrap();
        assert_eq!(data["password"], "fake password");
        assert_eq!(data["origin"], "https://example.test");
        let rx = request(
            3,
            "save",
            "https://example.test",
            "fake user",
            "another fake",
        );
        assert!(bridge.approve(&mut v, 3, None).is_err());
        assert!(serde_json::from_slice::<Value>(&rx.recv().unwrap()).unwrap()["error"].is_string());
        let rx = request(
            4,
            "save",
            "https://another.test",
            "dummy user",
            "dummy other password",
        );
        bridge.approve(&mut v, 4, None).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&rx.recv().unwrap()).unwrap()["saved"],
            true
        );
        assert_eq!(v.list().unwrap().len(), 2);
        let mut second = Entry::default();
        second.title = "Other account".into();
        second.username = "someone else".into();
        second.password = "other fake".into();
        second.website = "https://example.test".into();
        second.category = "Login".into();
        let second_id = v.save(second).unwrap();
        let rx = request(
            6,
            "save",
            "https://example.test",
            "fake user",
            "new fake password",
        );
        assert_eq!(bridge.review(&mut v).unwrap().unwrap().candidates.len(), 1);
        assert!(bridge.approve(&mut v, 6, Some(second_id.clone())).is_err());
        assert!(serde_json::from_slice::<Value>(&rx.recv().unwrap()).unwrap()["error"].is_string());
        let rx = request(
            7,
            "save",
            "https://example.test",
            "fake user",
            "new fake password",
        );
        bridge.approve(&mut v, 7, Some(entry.clone())).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&rx.recv().unwrap()).unwrap()["saved"],
            true
        );
        assert_eq!(
            v.secret(&entry, "password").unwrap().as_str(),
            "new fake password"
        );
        assert_eq!(
            v.secret(&second_id, "password").unwrap().as_str(),
            "other fake"
        );
        assert_eq!(v.list().unwrap().len(), 3);
        let rx = request(5, "fill", "https://example.test", "", "");
        v.lock();
        assert!(bridge.approve(&mut v, 5, Some(entry)).is_err());
        assert!(serde_json::from_slice::<Value>(&rx.recv().unwrap()).unwrap()["error"].is_string());
        drop(v);
        fs::remove_dir_all(dir).unwrap();
    }
}
