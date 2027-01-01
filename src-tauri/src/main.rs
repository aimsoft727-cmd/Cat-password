//! Local-only Tauri shell. The renderer never receives the vault key.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod biometrics;
#[cfg(target_os = "macos")]
mod browser;
use cat_vault::{Code, Detail, Entry, SecurityReport, Status, Summary, VaultFile};
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex, MutexGuard,
    },
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use zeroize::Zeroizing;

type Result<T> = std::result::Result<T, String>;
struct Copied {
    text: Zeroizing<String>,
    expires: Instant,
}
struct AppState {
    vault: Arc<Mutex<VaultFile>>,
    copied: Mutex<Option<Copied>>,
    auth_gate: Arc<Mutex<()>>,
    auth_epoch: Arc<AtomicU64>,
    #[cfg(target_os = "macos")]
    browser: Mutex<browser::BrowserBridge>,
}
fn lock_mutex<T>(m: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    m.lock()
        .map_err(|_| "Internal vault state is unavailable.".into())
}
fn err(e: cat_vault::Error) -> String {
    e.to_string()
}
fn clear_copied(app: &AppHandle, state: &AppState, force: bool) {
    if let Ok(mut copied) = state.copied.lock() {
        if copied
            .as_ref()
            .is_some_and(|x| force || x.expires <= Instant::now())
        {
            if let Some(old) = copied.take() {
                // Never erase an unrelated value copied after Cat Password.
                if let Ok(current) = app.clipboard().read_text() {
                    let current = Zeroizing::new(current);
                    if current.as_str() == old.text.as_str() {
                        let _ = app.clipboard().clear();
                    }
                }
            }
        }
    }
}
#[tauri::command]
fn status(state: State<'_, AppState>) -> Result<Status> {
    lock_mutex(&state.vault)?.status().map_err(err)
}
#[tauri::command]
async fn create_vault(password: String, state: State<'_, AppState>) -> Result<()> {
    let password = Zeroizing::new(password);
    let vault = state.vault.clone();
    let gate = state.auth_gate.clone();
    let epoch = state.auth_epoch.clone();
    let expected = epoch.load(Ordering::Acquire);
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = gate
            .try_lock()
            .map_err(|_| "Another unlock operation is in progress.".to_string())?;
        let mut vault = lock_mutex(&vault)?;
        if epoch.load(Ordering::Acquire) != expected {
            return Err("The vault is locked.".into());
        }
        vault.create(&password).map_err(err)
    })
    .await
    .map_err(|_| "Could not start vault worker.".to_string())?
}
#[tauri::command]
async fn unlock_vault(password: String, state: State<'_, AppState>) -> Result<()> {
    let password = Zeroizing::new(password);
    let vault = state.vault.clone();
    let gate = state.auth_gate.clone();
    let epoch = state.auth_epoch.clone();
    let expected = epoch.load(Ordering::Acquire);
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = gate
            .try_lock()
            .map_err(|_| "Another unlock operation is in progress.".to_string())?;
        let mut vault = lock_mutex(&vault)?;
        if epoch.load(Ordering::Acquire) != expected {
            return Err("The vault is locked.".into());
        }
        vault.unlock(&password).map_err(err)
    })
    .await
    .map_err(|_| "Could not start vault worker.".to_string())?
}
#[tauri::command]
fn touch_id_status() -> (bool, Option<bool>) {
    (
        biometrics::available(),
        biometrics::enrollment_status().ok(),
    )
}
#[tauri::command]
async fn touch_id_enable(password: String, state: State<'_, AppState>) -> Result<()> {
    let password = Zeroizing::new(password);
    let vault = state.vault.clone();
    let gate = state.auth_gate.clone();
    let epoch = state.auth_epoch.clone();
    let expected = epoch.load(Ordering::Acquire);
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = gate
            .try_lock()
            .map_err(|_| "Another unlock operation is in progress.".to_string())?;
        {
            let mut v = lock_mutex(&vault)?;
            if epoch.load(Ordering::Acquire) != expected {
                return Err("The vault is locked.".into());
            }
            v.verify_master(&password).map_err(err)?;
        }
        biometrics::enroll(&password).map_err(str::to_owned)?;
        // Confirm the stored item really can be retrieved with its biometric ACL.
        // Never return the passphrase to the webview and never keep an unverified enrollment.
        let verified = biometrics::retrieve()
            .map(|p| p.as_str() == password.as_str())
            .unwrap_or(false);
        let active = {
            let mut v = lock_mutex(&vault)?;
            epoch.load(Ordering::Acquire) == expected && v.status().map_err(err)?.unlocked
        };
        if !verified || !active {
            biometrics::remove().map_err(str::to_owned)?;
            return Err(biometrics::ENROLL_FAILED.into());
        }
        Ok(())
    })
    .await
    .map_err(|_| "Could not start vault worker.".to_string())?
}
#[tauri::command]
async fn touch_id_unlock(state: State<'_, AppState>) -> Result<()> {
    let vault = state.vault.clone();
    let gate = state.auth_gate.clone();
    let epoch = state.auth_epoch.clone();
    let expected = epoch.load(Ordering::Acquire);
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = gate
            .try_lock()
            .map_err(|_| "Another unlock operation is in progress.".to_string())?;
        let password = biometrics::retrieve().map_err(str::to_owned)?;
        let mut v = lock_mutex(&vault)?;
        if epoch.load(Ordering::Acquire) != expected || v.status().map_err(err)?.unlocked {
            return Err("The vault is locked.".into());
        }
        v.unlock(&password).map_err(err)
    })
    .await
    .map_err(|_| "Could not start vault worker.".to_string())?
}
#[tauri::command]
fn touch_id_disable(state: State<'_, AppState>) -> Result<()> {
    let _operation = state
        .auth_gate
        .try_lock()
        .map_err(|_| "Another unlock operation is in progress.".to_string())?;
    lock_mutex(&state.vault)?.touch().map_err(err)?;
    biometrics::remove().map_err(str::to_owned)
}
#[tauri::command]
fn lock_vault(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    {
        let mut vault = lock_mutex(&state.vault)?;
        state.auth_epoch.fetch_add(1, Ordering::AcqRel);
        vault.lock();
    }
    #[cfg(target_os = "macos")]
    if let Ok(b) = state.browser.lock() {
        b.cancel();
    }
    clear_copied(&app, &state, true);
    let _ = app.emit("vault-locked", ());
    Ok(())
}
#[tauri::command]
fn activity(state: State<'_, AppState>) -> Result<()> {
    lock_mutex(&state.vault)?.touch().map_err(err)
}
#[tauri::command]
fn list_items(state: State<'_, AppState>) -> Result<Vec<Summary>> {
    lock_mutex(&state.vault)?.list().map_err(err)
}
#[tauri::command]
fn item_detail(id: String, state: State<'_, AppState>) -> Result<Detail> {
    lock_mutex(&state.vault)?.detail(&id).map_err(err)
}
#[tauri::command]
fn edit_item(id: String, state: State<'_, AppState>) -> Result<Entry> {
    lock_mutex(&state.vault)?.edit(&id).map_err(err)
}
#[tauri::command]
fn save_item(item: Entry, state: State<'_, AppState>) -> Result<String> {
    lock_mutex(&state.vault)?.save(item).map_err(err)
}
#[tauri::command]
fn delete_item(id: String, state: State<'_, AppState>) -> Result<()> {
    lock_mutex(&state.vault)?.delete(&id).map_err(err)
}
#[tauri::command]
fn set_favorite(id: String, value: bool, state: State<'_, AppState>) -> Result<()> {
    lock_mutex(&state.vault)?.favorite(&id, value).map_err(err)
}
#[tauri::command]
fn reveal_secret(id: String, state: State<'_, AppState>) -> Result<String> {
    Ok(lock_mutex(&state.vault)?
        .secret(&id, "password")
        .map_err(err)?
        .to_string())
}
#[tauri::command]
fn copy_value(id: String, field: String, app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    let mut vault = lock_mutex(&state.vault)?;
    let v = vault.secret(&id, &field).map_err(err)?;
    let mut copied = lock_mutex(&state.copied)?;
    app.clipboard()
        .write_text(v.as_str())
        .map_err(|_| "Could not write clipboard.".to_string())?;
    *copied = Some(Copied {
        text: v,
        expires: Instant::now() + Duration::from_secs(30),
    });
    Ok(())
}
#[tauri::command]
fn copy_generated(value: String, app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    let mut vault = lock_mutex(&state.vault)?;
    vault.touch().map_err(err)?;
    let value = Zeroizing::new(value);
    if value.len() > 128 {
        return Err("Invalid generated value.".into());
    }
    let mut copied = lock_mutex(&state.copied)?;
    app.clipboard()
        .write_text(value.as_str())
        .map_err(|_| "Could not write clipboard.".to_string())?;
    *copied = Some(Copied {
        text: value,
        expires: Instant::now() + Duration::from_secs(30),
    });
    Ok(())
}
#[tauri::command]
fn copy_totp(id: String, app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    let mut vault = lock_mutex(&state.vault)?;
    vault.touch().map_err(err)?;
    let value = Zeroizing::new(vault.totp(&id).map_err(err)?.code);
    let mut copied = lock_mutex(&state.copied)?;
    app.clipboard()
        .write_text(value.as_str())
        .map_err(|_| "Could not write clipboard.".to_string())?;
    *copied = Some(Copied {
        text: value,
        expires: Instant::now() + Duration::from_secs(30),
    });
    Ok(())
}
#[tauri::command]
fn generate(length: usize, symbols: bool, state: State<'_, AppState>) -> Result<String> {
    lock_mutex(&state.vault)?.touch().map_err(err)?;
    Ok(cat_vault::generate_password(length, symbols)
        .map_err(err)?
        .to_string())
}
#[tauri::command]
fn totp(id: String, state: State<'_, AppState>) -> Result<Code> {
    lock_mutex(&state.vault)?.totp(&id).map_err(err)
}
#[tauri::command]
fn security_report(state: State<'_, AppState>) -> Result<SecurityReport> {
    lock_mutex(&state.vault)?.report().map_err(err)
}
#[tauri::command]
fn backup_vault(state: State<'_, AppState>) -> Result<String> {
    Ok(lock_mutex(&state.vault)?
        .backup()
        .map_err(err)?
        .to_string_lossy()
        .into_owned())
}
#[tauri::command]
fn browser_setup(state: State<'_, AppState>) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        if !lock_mutex(&state.vault)?.status().map_err(err)?.unlocked {
            return Err("The vault is locked.".into());
        }
        let mut bridge = lock_mutex(&state.browser)?;
        browser::register_host()?;
        bridge.start(state.vault.clone())?;
        return Ok(());
    }
    #[cfg(not(target_os = "macos"))]
    Err("Browser companion is available on macOS only.".into())
}
#[tauri::command]
fn browser_disable(state: State<'_, AppState>) {
    #[cfg(target_os = "macos")]
    if let Ok(mut b) = state.browser.lock() {
        b.stop();
    }
}
#[tauri::command]
fn browser_status(state: State<'_, AppState>) -> (bool, bool, Option<u64>) {
    #[cfg(target_os = "macos")]
    {
        return state
            .browser
            .lock()
            .map(|b| (true, b.enabled(), b.pending_id()))
            .unwrap_or((false, false, None));
    }
    #[cfg(not(target_os = "macos"))]
    (false, false, None)
}
#[tauri::command]
fn browser_review(state: State<'_, AppState>) -> Result<serde_json::Value> {
    #[cfg(target_os = "macos")]
    {
        let mut vault = lock_mutex(&state.vault)?;
        let bridge = lock_mutex(&state.browser)?;
        return serde_json::to_value(bridge.review(&mut vault)?)
            .map_err(|_| "Cannot display review.".into());
    }
    #[cfg(not(target_os = "macos"))]
    Err("Not available.".into())
}
#[tauri::command]
fn browser_approve(id: u64, selected: Option<String>, state: State<'_, AppState>) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        let mut vault = lock_mutex(&state.vault)?;
        return lock_mutex(&state.browser)?.approve(&mut vault, id, selected);
    }
    #[cfg(not(target_os = "macos"))]
    Err("Not available.".into())
}
#[tauri::command]
fn browser_decline(id: u64, state: State<'_, AppState>) {
    #[cfg(target_os = "macos")]
    if let Ok(b) = state.browser.lock() {
        b.decline(id);
    }
}
fn main() {
    #[cfg(target_os = "macos")]
    if browser::host_if_requested() {
        return;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let path = app.path().app_local_data_dir()?.join("vault.cat");
            app.manage(AppState {
                vault: Arc::new(Mutex::new(VaultFile::open(path)?)),
                copied: Mutex::new(None),
                auth_gate: Arc::new(Mutex::new(())),
                auth_epoch: Arc::new(AtomicU64::new(0)),
                #[cfg(target_os = "macos")]
                browser: Mutex::new(browser::BrowserBridge::default()),
            });
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(1));
                let state = handle.state::<AppState>();
                let expired = state
                    .vault
                    .lock()
                    .map(|mut v| {
                        let expired = v.expire();
                        if expired {
                            state.auth_epoch.fetch_add(1, Ordering::AcqRel);
                        }
                        expired
                    })
                    .unwrap_or(false);
                clear_copied(&handle, &state, expired);
                if expired {
                    #[cfg(target_os = "macos")]
                    if let Ok(b) = state.browser.lock() {
                        b.cancel();
                    }
                    let _ = handle.emit("vault-locked", ());
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            status,
            create_vault,
            unlock_vault,
            touch_id_status,
            touch_id_enable,
            touch_id_unlock,
            touch_id_disable,
            lock_vault,
            activity,
            list_items,
            item_detail,
            edit_item,
            save_item,
            delete_item,
            set_favorite,
            reveal_secret,
            copy_value,
            copy_generated,
            copy_totp,
            generate,
            totp,
            security_report,
            backup_vault,
            browser_setup,
            browser_disable,
            browser_status,
            browser_review,
            browser_approve,
            browser_decline
        ])
        .build(tauri::generate_context!())
        .expect("Could not initialise Cat Password")
        .run(|app, event| {
            if matches!(
                event,
                tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
            ) {
                let state = app.state::<AppState>();
                if let Ok(mut vault) = state.vault.lock() {
                    state.auth_epoch.fetch_add(1, Ordering::AcqRel);
                    vault.lock();
                }
                #[cfg(target_os = "macos")]
                if let Ok(mut b) = state.browser.lock() {
                    b.stop();
                }
                clear_copied(app, &state, true);
            }
        });
}
