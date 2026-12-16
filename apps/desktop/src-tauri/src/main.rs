use catnip_core::{decrypt_file, decrypt_vault, encrypt_file, encrypt_vault, generate_password, VaultData};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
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

fn persist(path: &Path, data: &VaultData, password: &str) -> Result<(), String> {
    let bytes = encrypt_vault(data, password).map_err(|e| e.to_string())?;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let parent_existed = parent.exists();
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    if !parent_existed {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    }
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    temporary.write_all(&bytes).map_err(|e| e.to_string())?;
    temporary.as_file().sync_all().map_err(|e| e.to_string())?;
    temporary
        .persist(path)
        .map_err(|e| format!("cannot atomically replace vault: {}", e.error))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn generate_secure_password(length: usize) -> Result<String, String> {
    generate_password(length).map_err(|error| error.to_string())
}

#[tauri::command]
fn default_vault_path() -> Result<String, String> {
    let base = dirs::data_local_dir().ok_or("could not determine user data directory")?;
    Ok(base.join("catnip").join("vault.catnip").to_string_lossy().into_owned())
}

#[tauri::command]
fn open_vault(path: String, password: String, create: bool, state: State<'_, AppState>) -> Result<bool, String> {
    if password.len() < 12 {
        return Err("master password must be at least 12 bytes".into());
    }
    let path = PathBuf::from(path);
    let pass = Zeroizing::new(password);
    let data = if create {
        if path.exists() {
            return Err("vault file already exists".into());
        }
        let data = VaultData::default();
        let session = Session { path, password: pass, data };
        persist(&session.path, &session.data, &session.password)?;
        let mut guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
        *guard = Some(session);
        return Ok(true);
    } else {
        let file = fs::File::open(&path).map_err(|e| format!("cannot read vault: {e}"))?;
        let mut bytes = Vec::new();
        file.take((24 * 1024 * 1024 + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("cannot read vault: {e}"))?;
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
    let mut updated = session.data.clone();
    updated.insert(name, value);
    persist(&session.path, &updated, &session.password)?;
    session.data = updated;
    Ok(true)
}

#[tauri::command]
fn delete_entry(name: String, state: State<'_, AppState>) -> Result<bool, String> {
    let mut guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    let session = guard.as_mut().ok_or("vault is locked")?;
    let mut updated = session.data.clone();
    if updated.remove(&name).is_none() {
        return Err("entry not found".into());
    }
    persist(&session.path, &updated, &session.password)?;
    session.data = updated;
    Ok(true)
}

#[tauri::command]
fn lock_vault(state: State<'_, AppState>) -> Result<bool, String> {
    let mut guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    *guard = None;
    Ok(true)
}

fn process_file(input: String, output: String, password: String, encrypt: bool) -> Result<bool, String> {
    if password.len() < 12 {
        return Err("file passphrase must be at least 12 bytes".into());
    }
    let pass = Zeroizing::new(password);
    let input_path = PathBuf::from(input);
    let output_path = PathBuf::from(output);
    if output_path.exists() {
        return Err("output file already exists; choose a new destination".into());
    }
    let mut source = fs::File::open(&input_path)
        .map_err(|e| format!("cannot open input file: {e}"))?;
    let parent = output_path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("cannot create output directory: {e}"))?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("cannot create temporary output: {e}"))?;
    if encrypt {
        encrypt_file(&mut source, &mut temporary, &pass).map_err(|e| e.to_string())?;
    } else {
        decrypt_file(&mut source, &mut temporary, &pass).map_err(|e| e.to_string())?;
    }
    temporary.as_file().sync_all().map_err(|e| format!("cannot sync output: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temporary.as_file().set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("cannot secure output permissions: {e}"))?;
    }
    temporary.persist_noclobber(&output_path)
        .map_err(|e| format!("cannot publish output file: {}", e.error))?;
    Ok(true)
}

#[tauri::command]
fn encrypt_file_for_transfer(input: String, output: String, password: String) -> Result<bool, String> {
    process_file(input, output, password, true)
}

#[tauri::command]
fn decrypt_file_from_transfer(input: String, output: String, password: String) -> Result<bool, String> {
    process_file(input, output, password, false)
}


#[tauri::command]
fn change_master_password(new_password: String, state: State<'_, AppState>) -> Result<bool, String> {
    if new_password.len() < 12 {
        return Err("master password must be at least 12 bytes".into());
    }
    let new_password = Zeroizing::new(new_password);
    let mut guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    let session = guard.as_mut().ok_or("vault is locked")?;
    persist(&session.path, &session.data, &new_password)?;
    session.password = new_password;
    Ok(true)
}

#[tauri::command]
fn backup_vault(destination: String, state: State<'_, AppState>) -> Result<bool, String> {
    let guard = state.0.lock().map_err(|_| "vault state is unavailable")?;
    let session = guard.as_ref().ok_or("vault is locked")?;
    let destination = PathBuf::from(destination);
    if destination.exists() {
        return Err("backup destination already exists; choose a new file".into());
    }
    let parent = destination.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("cannot create backup directory: {e}"))?;
    let mut source = fs::File::open(&session.path).map_err(|e| format!("cannot read vault: {e}"))?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("cannot create backup temporary file: {e}"))?;
    std::io::copy(&mut source, &mut temporary).map_err(|e| format!("cannot copy encrypted vault: {e}"))?;
    temporary.as_file().sync_all().map_err(|e| format!("cannot sync backup: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temporary.as_file().set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("cannot secure backup permissions: {e}"))?;
    }
    temporary.persist_noclobber(&destination)
        .map_err(|e| format!("cannot publish backup: {}", e.error))?;
    Ok(true)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            default_vault_path,
            generate_secure_password,
            change_master_password,
            backup_vault,
            encrypt_file_for_transfer,
            decrypt_file_from_transfer,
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
