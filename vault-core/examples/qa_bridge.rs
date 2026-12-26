//! Test-only stdio transport for exercising the real Rust vault from a browser fixture.
//! Creates a temporary vault only. No native clipboard, Tauri IPC or networking.
use cat_vault::{generate_password, Entry, VaultFile};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

fn dispatch(v: &mut VaultFile, cmd: &str, a: &Value) -> Result<Value, String> {
    let s = |key: &str| a[key].as_str().unwrap_or_default();
    let err = |e: cat_vault::Error| e.to_string();
    match cmd {
        "status" => Ok(json!(v.status().map_err(err)?)),
        "create_vault" => { v.create(s("password")).map_err(err)?; Ok(Value::Null) }
        "unlock_vault" => { v.unlock(s("password")).map_err(err)?; Ok(Value::Null) }
        "lock_vault" => { v.lock(); Ok(Value::Null) }
        "activity" => { v.touch().map_err(err)?; Ok(Value::Null) }
        "list_items" => Ok(json!(v.list().map_err(err)?)),
        "item_detail" => Ok(json!(v.detail(s("id")).map_err(err)?)),
        "edit_item" => Ok(json!(v.edit(s("id")).map_err(err)?)),
        "save_item" => { let entry: Entry = serde_json::from_value(a["item"].clone()).map_err(|e| e.to_string())?; Ok(json!(v.save(entry).map_err(err)?)) }
        "delete_item" => { v.delete(s("id")).map_err(err)?; Ok(Value::Null) }
        "set_favorite" => { v.favorite(s("id"), a["value"].as_bool().unwrap_or(false)).map_err(err)?; Ok(Value::Null) }
        "reveal_secret" => Ok(json!(v.secret(s("id"), "password").map_err(err)?.as_str())),
        "copy_value" => { let _ = v.secret(s("id"), s("field")).map_err(err)?; Ok(Value::Null) }
        "copy_totp" => { let _ = v.totp(s("id")).map_err(err)?; Ok(Value::Null) }
        "copy_generated" => { v.touch().map_err(err)?; Ok(Value::Null) }
        "generate" => { v.touch().map_err(err)?; Ok(json!(generate_password(a["length"].as_u64().unwrap_or(24) as usize, a["symbols"].as_bool().unwrap_or(true)).map_err(err)?.as_str())) }
        "totp" => Ok(json!(v.totp(s("id")).map_err(err)?)),
        "security_report" => Ok(json!(v.report().map_err(err)?)),
        "backup_vault" => Ok(json!(v.backup().map_err(err)?.to_string_lossy())),
        _ => Err("Unsupported QA command".into()),
    }
}
fn main() {
    let dir = tempfile::tempdir().expect("Temporary test directory");
    let path = dir.path().join("vault.cat");
    let mut vault = VaultFile::open(&path).expect("Temporary test vault");
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let result = serde_json::from_str::<Value>(&line).map_err(|e| e.to_string()).and_then(|r| dispatch(&mut vault, r["cmd"].as_str().unwrap_or_default(), &r["args"]));
        let response = match result { Ok(value) => json!({"ok": value}), Err(error) => json!({"error": error}) };
        println!("{response}");
        io::stdout().flush().expect("QA response");
    }
}
