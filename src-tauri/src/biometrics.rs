//! Opt-in Touch ID credential storage. Native Keychain enforces biometric access.
//! Never falls back to the legacy file-based Keychain or password-based ACL.
use zeroize::Zeroizing;

pub const UNAVAILABLE: &str = "Touch ID is unavailable. Use your master passphrase.";
pub const ENROLL_FAILED: &str =
    "Touch ID could not be enabled. A signed Mac app and enrolled Touch ID are required.";
pub const DELETE_FAILED: &str = "Touch ID could not be disabled.";
pub const STATUS_FAILED: &str = "Touch ID enrollment status is unavailable.";
pub const ALREADY_ENABLED: &str = "Touch ID is already enabled. Disable it before re-enabling.";

#[cfg(not(target_os = "macos"))]
pub fn available() -> bool {
    false
}
#[cfg(not(target_os = "macos"))]
pub fn enrollment_status() -> Result<bool, &'static str> {
    Err(UNAVAILABLE)
}
#[cfg(not(target_os = "macos"))]
pub fn enrolled() -> bool {
    false
}
#[cfg(not(target_os = "macos"))]
pub fn enroll(_: &str) -> Result<(), &'static str> {
    Err(UNAVAILABLE)
}
#[cfg(not(target_os = "macos"))]
pub fn retrieve() -> Result<Zeroizing<String>, &'static str> {
    Err(UNAVAILABLE)
}
#[cfg(not(target_os = "macos"))]
pub fn remove() -> Result<(), &'static str> {
    Err(UNAVAILABLE)
}

#[cfg(target_os = "macos")]
mod native {
    use super::*;
    use std::{
        ffi::{c_char, c_void},
        ptr,
    };
    type CF = *const c_void;
    type Index = isize;
    type OSStatus = i32;
    // Public macOS SDK constants: SecAccessControlCreateFlags, CFStringEncoding.
    const BIOMETRY_CURRENT_SET: usize = 1 << 3;
    const UTF8: u32 = 0x0800_0100;
    const SUCCESS: OSStatus = 0;
    const ITEM_NOT_FOUND: OSStatus = -25300;
    const DUPLICATE_ITEM: OSStatus = -25299;
    const INTERACTION_NOT_ALLOWED: OSStatus = -25308;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFBooleanTrue: CF;
        static kCFAllocatorNull: CF;
        static kCFTypeDictionaryKeyCallBacks: u8;
        static kCFTypeDictionaryValueCallBacks: u8;
        fn CFRelease(value: CF);
        fn CFGetTypeID(value: CF) -> usize;
        fn CFDataGetTypeID() -> usize;
        fn CFStringGetTypeID() -> usize;
        fn CFStringGetCString(
            value: CF,
            buffer: *mut c_char,
            buffer_size: Index,
            encoding: u32,
        ) -> u8;
        fn CFDataGetLength(value: CF) -> Index;
        fn CFDataGetBytePtr(value: CF) -> *const u8;
        fn CFDataCreateWithBytesNoCopy(
            allocator: CF,
            bytes: *const u8,
            len: Index,
            bytes_deallocator: CF,
        ) -> CF;
        fn CFStringCreateWithBytes(
            allocator: CF,
            bytes: *const u8,
            num_bytes: Index,
            encoding: u32,
            is_external: u8,
        ) -> CF;
        fn CFDictionaryCreate(
            allocator: CF,
            keys: *const CF,
            values: *const CF,
            num_values: Index,
            key_callbacks: *const c_void,
            value_callbacks: *const c_void,
        ) -> CF;
    }

    #[link(name = "Security", kind = "framework")]
    extern "C" {
        static kSecClass: CF;
        static kSecClassGenericPassword: CF;
        static kSecAttrService: CF;
        static kSecAttrAccount: CF;
        static kSecAttrAccessGroup: CF;
        static kSecAttrAccessControl: CF;
        static kSecAttrAccessibleWhenUnlockedThisDeviceOnly: CF;
        static kSecValueData: CF;
        static kSecUseDataProtectionKeychain: CF;
        static kSecReturnData: CF;
        static kSecReturnAttributes: CF;
        static kSecMatchLimit: CF;
        static kSecMatchLimitOne: CF;
        static kSecUseAuthenticationUI: CF;
        static kSecUseAuthenticationUIFail: CF;
        static kSecUseOperationPrompt: CF;
        fn SecTaskCreateFromSelf(allocator: CF) -> CF;
        fn SecTaskCopyValueForEntitlement(task: CF, entitlement: CF, error: *mut CF) -> CF;
        fn SecAccessControlCreateWithFlags(
            allocator: CF,
            protection: CF,
            flags: usize,
            error: *mut CF,
        ) -> CF;
        fn SecItemAdd(attributes: CF, result: *mut CF) -> OSStatus;
        fn SecItemCopyMatching(query: CF, result: *mut CF) -> OSStatus;
        fn SecItemDelete(query: CF) -> OSStatus;
    }

    #[link(name = "LocalAuthentication", kind = "framework")]
    extern "C" {
        #[link_name = "OBJC_CLASS_$_LAContext"]
        static LA_CONTEXT_CLASS: u8;
    }
    #[link(name = "objc")]
    extern "C" {
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
        fn objc_autoreleasePoolPush() -> *mut c_void;
        fn objc_autoreleasePoolPop(pool: *mut c_void);
    }

    struct Owned(CF);
    impl Owned {
        fn new(value: CF) -> Option<Self> {
            if value.is_null() {
                None
            } else {
                Some(Self(value))
            }
        }
        fn string(s: &str) -> Option<Self> {
            // SAFETY: exact UTF-8 buffer and length; CF creates its own string.
            Self::new(unsafe {
                CFStringCreateWithBytes(ptr::null(), s.as_ptr(), s.len() as Index, UTF8, 0)
            })
        }
        fn dict(pairs: &[(CF, CF)]) -> Option<Self> {
            let keys: Vec<CF> = pairs.iter().map(|p| p.0).collect();
            let values: Vec<CF> = pairs.iter().map(|p| p.1).collect();
            // SAFETY: arrays have matching lengths; CF type callbacks retain each object.
            Self::new(unsafe {
                CFDictionaryCreate(
                    ptr::null(),
                    keys.as_ptr(),
                    values.as_ptr(),
                    pairs.len() as Index,
                    ptr::addr_of!(kCFTypeDictionaryKeyCallBacks).cast(),
                    ptr::addr_of!(kCFTypeDictionaryValueCallBacks).cast(),
                )
            })
        }
    }
    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: adopted successful Create/Copy result, released exactly once.
            unsafe { CFRelease(self.0) }
        }
    }

    // Check the signed app-specific access group, not merely sensor presence.
    // The OS also validates entitlement authorization when accessing SecItem.
    fn app_group() -> Option<Owned> {
        let task = Owned::new(unsafe { SecTaskCreateFromSelf(ptr::null()) })?;
        let key = Owned::string("com.apple.application-identifier")?;
        let mut error = ptr::null();
        let value =
            Owned::new(unsafe { SecTaskCopyValueForEntitlement(task.0, key.0, &mut error) });
        drop(Owned::new(error));
        let value = value?;
        let mut buffer = [0u8; 256];
        unsafe {
            if CFGetTypeID(value.0) != CFStringGetTypeID()
                || CFStringGetCString(
                    value.0,
                    buffer.as_mut_ptr().cast(),
                    buffer.len() as Index,
                    UTF8,
                ) == 0
            {
                return None;
            }
        }
        let end = buffer.iter().position(|byte| *byte == 0)?;
        let text = std::str::from_utf8(&buffer[..end]).ok()?;
        let prefix = text.strip_suffix(".com.catpassword.desktop")?;
        if prefix.len() != 10
            || !prefix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() && !b.is_ascii_lowercase())
        {
            return None;
        }
        Some(value)
    }

    // LAContext.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics).
    // This only asks the OS for availability; it does not trigger a prompt.
    pub fn available() -> bool {
        if app_group().is_none() {
            return false;
        }
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let class = ptr::addr_of!(LA_CONTEXT_CLASS).cast_mut().cast();
            let send_obj: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let send_policy: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                isize,
                *mut *mut c_void,
            ) -> i8 = std::mem::transmute(objc_msgSend as *const ());
            let release: unsafe extern "C" fn(*mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let context = send_obj(class, sel_registerName(b"new\0".as_ptr().cast()));
            let capable = !context.is_null()
                && send_policy(
                    context,
                    sel_registerName(b"canEvaluatePolicy:error:\0".as_ptr().cast()),
                    1,
                    ptr::null_mut(),
                ) != 0;
            if !context.is_null() {
                release(context, sel_registerName(b"release\0".as_ptr().cast()));
            }
            objc_autoreleasePoolPop(pool);
            capable
        }
    }

    fn query(f: impl FnOnce(&mut Vec<(CF, CF)>) -> OSStatus) -> Option<OSStatus> {
        let service = Owned::string("com.catpassword.desktop.touch-id.v1")?;
        let account = Owned::string("master-passphrase")?;
        let group = app_group()?;
        // SAFETY: these SDK constants refer to immutable CF strings and boolean.
        let mut pairs = unsafe {
            vec![
                (kSecClass, kSecClassGenericPassword),
                (kSecAttrService, service.0),
                (kSecAttrAccount, account.0),
                (kSecAttrAccessGroup, group.0),
                (kSecUseDataProtectionKeychain, kCFBooleanTrue),
            ]
        };
        Some(f(&mut pairs))
    }

    pub fn enrollment_status() -> Result<bool, &'static str> {
        let status = query(|pairs| {
            // This checks attributes only and never triggers Touch ID.
            unsafe {
                pairs.extend([
                    (kSecReturnAttributes, kCFBooleanTrue),
                    (kSecMatchLimit, kSecMatchLimitOne),
                    (kSecUseAuthenticationUI, kSecUseAuthenticationUIFail),
                ]);
            }
            let Some(dict) = Owned::dict(pairs) else {
                return ITEM_NOT_FOUND;
            };
            let mut result = ptr::null();
            let status = unsafe { SecItemCopyMatching(dict.0, &mut result) };
            drop(Owned::new(result));
            status
        });
        match status {
            Some(SUCCESS) => Ok(true),
            Some(ITEM_NOT_FOUND) => Ok(false),
            // Not allowed is not proof an item exists; do not say enabled.
            _ => Err(STATUS_FAILED),
        }
    }

    pub fn enrolled() -> bool {
        enrollment_status() == Ok(true)
    }

    pub fn enroll(passphrase: &str) -> Result<(), &'static str> {
        // No public API to bypass the biometric ACL; if Security rejects the
        // flags or signing/access group, this fails without saving anything.
        if !available() || passphrase.is_empty() || passphrase.len() > 65536 {
            return Err(ENROLL_FAILED);
        }
        let mut error = ptr::null();
        let control = Owned::new(unsafe {
            SecAccessControlCreateWithFlags(
                ptr::null(),
                kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
                BIOMETRY_CURRENT_SET,
                &mut error,
            )
        });
        drop(Owned::new(error));
        let control = control.ok_or(ENROLL_FAILED)?;
        // The borrowed buffer outlives the call and its CFData. No extra
        // app-side plaintext allocation from CFDataCreate.
        let data = Owned::new(unsafe {
            CFDataCreateWithBytesNoCopy(
                ptr::null(),
                passphrase.as_ptr(),
                passphrase.len() as Index,
                kCFAllocatorNull,
            )
        })
        .ok_or(ENROLL_FAILED)?;
        match query(|pairs| {
            unsafe {
                pairs.extend([(kSecAttrAccessControl, control.0), (kSecValueData, data.0)]);
            }
            let Some(dict) = Owned::dict(pairs) else {
                return ITEM_NOT_FOUND;
            };
            unsafe { SecItemAdd(dict.0, ptr::null_mut()) }
        }) {
            Some(SUCCESS) => Ok(()),
            Some(DUPLICATE_ITEM) => Err(ALREADY_ENABLED),
            _ => Err(ENROLL_FAILED),
        }
    }

    pub fn retrieve() -> Result<Zeroizing<String>, &'static str> {
        // Query data only on explicit opt-in click. Security owns the prompt
        // and releases the data only after satisfying the item's ACL.
        if !available() {
            return Err(UNAVAILABLE);
        }
        let prompt = Owned::string("Unlock Cat Password with Touch ID").ok_or(UNAVAILABLE)?;
        let mut result = ptr::null();
        let status = query(|pairs| {
            unsafe {
                pairs.extend([
                    (kSecReturnData, kCFBooleanTrue),
                    (kSecMatchLimit, kSecMatchLimitOne),
                    (kSecUseOperationPrompt, prompt.0),
                ]);
            }
            let Some(dict) = Owned::dict(pairs) else {
                return ITEM_NOT_FOUND;
            };
            unsafe { SecItemCopyMatching(dict.0, &mut result) }
        });
        let result = Owned::new(result);
        if status != Some(SUCCESS) {
            return Err(UNAVAILABLE);
        }
        let result = result.ok_or(UNAVAILABLE)?;
        // Never return the master passphrase to the renderer.
        unsafe {
            if CFGetTypeID(result.0) != CFDataGetTypeID() {
                return Err(UNAVAILABLE);
            }
            let len = CFDataGetLength(result.0);
            let bytes = CFDataGetBytePtr(result.0);
            if len <= 0 || len > 65536 || bytes.is_null() {
                return Err(UNAVAILABLE);
            }
            let value = std::str::from_utf8(std::slice::from_raw_parts(bytes, len as usize))
                .map_err(|_| UNAVAILABLE)?;
            Ok(Zeroizing::new(value.to_owned()))
        }
    }

    pub fn remove() -> Result<(), &'static str> {
        match query(|pairs| {
            let Some(dict) = Owned::dict(pairs) else {
                return INTERACTION_NOT_ALLOWED;
            };
            unsafe { SecItemDelete(dict.0) }
        }) {
            Some(SUCCESS | ITEM_NOT_FOUND) => Ok(()),
            _ => Err(DELETE_FAILED),
        }
    }
}

#[cfg(target_os = "macos")]
pub use native::{available, enroll, enrolled, enrollment_status, remove, retrieve};
