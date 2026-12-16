use catnip_core::{decrypt_vault, encrypt_vault, VaultData};
use clap::{Parser, Subcommand};
use std::{fs, io::Write, path::{Path, PathBuf}};
use zeroize::Zeroizing;

#[derive(Parser)]
#[command(name = "catnip", version, about = "Local-first encrypted vault")]
struct Cli {
    /// Vault file location (defaults to the per-user CATNIP data directory).
    #[arg(long, global = true)]
    vault: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new encrypted vault.
    Init,
    /// Add or replace a named secret (value is prompted, not exposed in shell history).
    Put { name: String },
    /// Print a secret to stdout.
    Get { name: String },
    /// List entry names (never values).
    List,
    /// Delete an entry.
    Delete { name: String },
}

fn default_path() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir().ok_or("could not determine the user data directory; pass --vault explicitly")?;
    Ok(base.join("catnip").join("vault.catnip"))
}

fn password(prompt: &str) -> Result<Zeroizing<String>, String> {
    rpassword::prompt_password(prompt)
        .map(Zeroizing::new)
        .map_err(|e| format!("password prompt failed: {e}"))
}

fn load(path: &Path) -> Result<(VaultData, Zeroizing<String>), String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let pass = password("Master password: ")?;
    let data = decrypt_vault(&bytes, &pass).map_err(|e| e.to_string())?;
    Ok((data, pass))
}

fn save(path: &Path, data: &VaultData, pass: &str) -> Result<(), String> {
    let bytes = encrypt_vault(data, pass).map_err(|e| e.to_string())?;
    let parent = path.parent().ok_or("vault path has no parent directory")?;
    fs::create_dir_all(parent).map_err(|e| format!("cannot create vault directory: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("cannot secure vault directory permissions: {e}"))?;
    }
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("cannot create temporary vault: {e}"))?;
    temporary.write_all(&bytes)
        .map_err(|e| format!("cannot write vault: {e}"))?;
    temporary.as_file().sync_all()
        .map_err(|e| format!("cannot sync vault: {e}"))?;
    temporary.persist(path)
        .map_err(|e| format!("cannot atomically replace vault: {}", e.error))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("cannot secure vault file permissions: {e}"))?;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let path = cli.vault.map(Ok).unwrap_or_else(default_path)?;
    match cli.command {
        Command::Init => {
            if path.exists() { return Err(format!("{} already exists", path.display())); }
            let first = password("Choose master password: ")?;
            let second = password("Repeat master password: ")?;
            if first != second { return Err("passwords do not match".into()); }
            if first.len() < 12 { return Err("use a master password of at least 12 bytes".into()); }
            save(&path, &VaultData::default(), &first)?;
            println!("Created encrypted vault at {}", path.display());
        }
        Command::Put { name } => {
            if name.trim().is_empty() { return Err("entry name cannot be empty".into()); }
            let (mut data, pass) = load(&path)?;
            let value = password("Secret value (input hidden): ")?;
            data.insert(name.clone(), value.to_string());
            save(&path, &data, &pass)?;
            println!("Saved '{name}'.");
        }
        Command::Get { name } => {
            let (data, _) = load(&path)?;
            let entry = data.get(&name).ok_or_else(|| format!("entry '{name}' not found"))?;
            println!("{}", entry.value.as_str());
        }
        Command::List => {
            let (data, _) = load(&path)?;
            if data.entries.is_empty() { println!("Vault is empty."); }
            for name in data.entries.keys() { println!("{name}"); }
        }
        Command::Delete { name } => {
            let (mut data, pass) = load(&path)?;
            if data.remove(&name).is_none() { return Err(format!("entry '{name}' not found")); }
            save(&path, &data, &pass)?;
            println!("Deleted '{name}'.");
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("catnip: {error}");
        std::process::exit(1);
    }
}
