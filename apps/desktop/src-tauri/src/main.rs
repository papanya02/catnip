use catnip_core::{decrypt_vault, encrypt_vault, VaultData};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    sync::Mutex,
};
use tauri::State;
use zeroize::Zeroizing;

#[derive(Default)]
struct AppState(Mutex<Option<Session>>);

struct Session {
    path: PathBuf,
    password: Zeroizing<String>,
    data: VaultData,
}

fn persist(session: &Session) -> Result<(), String> {
    let bytes = encrypt_vault(&session.data, &session.password).map_err(|e| e.to_string())?;
    let parent = session.path.parent().ok_or("vault path has no parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    }
    let tmp = session.path.with_extension("catnip.tmp");
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp).map_err(|e| e.to_string())?;
    file.write_all(&bytes).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    fs::rename(&tmp, &session.path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&session.path, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn default_vault_path() -> Result<String, String> {
    let base = dirs::data_local_dir().ok_or("could not determine user data directory")?;
    Ok(base.join("catnip").join("vault.catnip").to_string_lossy().into_owned())
}

#[tauri::command]
fn open_vault(path: String, password: String, create: bool, state: State<'_, AppState>) -> Result<bool, String> {
    if password.len() < 12 {
        return Err("master password must be at least 12 characters".into());
    }
    let path = PathBuf::from(path);
    let pass = Zeroizing::new(password);
    let data = if create {
        if path.exists() {
            return Err("vault file already exists".into());
        }
        let data = VaultData::default();
        let session = Session { path, password: pass, data };
        persist(&session)?;
        let mut guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
        *guard = Some(session);
        return Ok(true);
    } else {
        let bytes = fs::read(&path).map_err(|e| format!("cannot read vault: {e}"))?;
        decrypt_vault(&bytes, &pass).map_err(|e| e.to_string())?
    };
    let mut guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    *guard = Some(Session { path, password: pass, data });
    Ok(true)
}

#[tauri::command]
fn list_entries(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    let session = guard.as_ref().ok_or("vault is locked")?;
    Ok(session.data.entries.keys().cloned().collect())
}

#[tauri::command]
fn get_entry(name: String, state: State<'_, AppState>) -> Result<String, String> {
    let guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    let session = guard.as_ref().ok_or("vault is locked")?;
    session.data.get(&name).map(|entry| entry.value.to_string()).ok_or_else(|| "entry not found".into())
}

#[tauri::command]
fn put_entry(name: String, value: String, state: State<'_, AppState>) -> Result<bool, String> {
    if name.trim().is_empty() || value.is_empty() {
        return Err("name and value are required".into());
    }
    let mut guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    let session = guard.as_mut().ok_or("vault is locked")?;
    session.data.insert(name, value);
    persist(session)?;
    Ok(true)
}

#[tauri::command]
fn delete_entry(name: String, state: State<'_, AppState>) -> Result<bool, String> {
    let mut guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    let session = guard.as_mut().ok_or("vault is locked")?;
    if session.data.remove(&name).is_none() {
        return Err("entry not found".into());
    }
    persist(session)?;
    Ok(true)
}

#[tauri::command]
fn lock_vault(state: State<'_, AppState>) -> Result<bool, String> {
    let mut guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    *guard = None;
    Ok(true)
}

fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            default_vault_path,
            open_vault,
            list_entries,
            get_entry,
            put_entry,
            delete_entry,
            lock_vault
        ])
        .run(tauri::generate_context!())
        .expect("error while running CATNIP desktop");
}
