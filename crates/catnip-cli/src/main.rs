use catnip_core::{decrypt_file, decrypt_vault, encrypt_file, encrypt_vault, generate_password, VaultData};
use clap::{Parser, Subcommand};
use std::{fs, io::{Read, Write}, path::{Path, PathBuf}};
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
    /// Generate a strong random password and print it to stdout.
    Generate {
        /// Password length (12–128 characters).
        #[arg(long, default_value_t = 24)]
        length: usize,
    },
    /// Encrypt any file into a portable .catnip encrypted container.
    Encrypt { input: PathBuf, output: PathBuf },
    /// Decrypt a .catnip container into a new file. Existing output files are never overwritten.
    Decrypt { input: PathBuf, output: PathBuf },
    /// Re-encrypt the vault with a new master password.
    ChangePassword,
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
    let file = fs::File::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take((24 * 1024 * 1024 + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let pass = password("Master password: ")?;
    let data = decrypt_vault(&bytes, &pass).map_err(|e| e.to_string())?;
    Ok((data, pass))
}

fn save(path: &Path, data: &VaultData, pass: &str) -> Result<(), String> {
    let bytes = encrypt_vault(data, pass).map_err(|e| e.to_string())?;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("cannot create vault directory: {e}"))?;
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

fn atomic_output<F>(path: &Path, operation: F) -> Result<(), String>
where
    F: FnOnce(&mut tempfile::NamedTempFile) -> Result<(), String>,
{
    if path.exists() {
        return Err(format!("refusing to overwrite existing file: {}", path.display()));
    }
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("cannot create output directory: {e}"))?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("cannot create temporary output: {e}"))?;
    operation(&mut temporary)?;
    temporary.as_file().sync_all().map_err(|e| format!("cannot sync output: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temporary.as_file().set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("cannot secure output permissions: {e}"))?;
    }
    temporary.persist_noclobber(path)
        .map_err(|e| format!("cannot publish output file: {}", e.error))?;
    Ok(())
}

fn run() -> Result<(), String> {
    let Cli { vault, command } = Cli::parse();
    let vault_path = || vault.clone().map(Ok).unwrap_or_else(default_path);
    match command {
        Command::Init => {
            let path = vault_path()?;
            if path.exists() { return Err(format!("{} already exists", path.display())); }
            let first = password("Choose master password: ")?;
            let second = password("Repeat master password: ")?;
            if first != second { return Err("passwords do not match".into()); }
            if first.len() < 12 { return Err("use a master password of at least 12 bytes".into()); }
            save(&path, &VaultData::default(), &first)?;
            println!("Created encrypted vault at {}", path.display());
        }
        Command::Put { name } => {
            let path = vault_path()?;
            if name.trim().is_empty() { return Err("entry name cannot be empty".into()); }
            let (mut data, pass) = load(&path)?;
            let value = password("Secret value (input hidden): ")?;
            data.insert(name.clone(), value.to_string());
            save(&path, &data, &pass)?;
            println!("Saved '{name}'.");
        }
        Command::Get { name } => {
            let path = vault_path()?;
            let (data, _) = load(&path)?;
            let entry = data.get(&name).ok_or_else(|| format!("entry '{name}' not found"))?;
            println!("{}", entry.value.as_str());
        }
        Command::List => {
            let path = vault_path()?;
            let (data, _) = load(&path)?;
            if data.entries.is_empty() { println!("Vault is empty."); }
            for name in data.entries.keys() { println!("{name}"); }
        }
        Command::Delete { name } => {
            let path = vault_path()?;
            let (mut data, pass) = load(&path)?;
            if data.remove(&name).is_none() { return Err(format!("entry '{name}' not found")); }
            save(&path, &data, &pass)?;
            println!("Deleted '{name}'.");
        }
        Command::ChangePassword => {
            let path = vault_path()?;
            let (data, _) = load(&path)?;
            let first = password("New master password: ")?;
            let second = password("Repeat new master password: ")?;
            if first != second { return Err("passwords do not match".into()); }
            if first.len() < 12 { return Err("use a master password of at least 12 bytes".into()); }
            save(&path, &data, &first)?;
            println!("Master password changed; vault re-encrypted with envelope v2.");
        }
        Command::Generate { length } => {
            println!("{}", generate_password(length).map_err(|e| e.to_string())?);
        }
        Command::Encrypt { input, output } => {
            let mut source = fs::File::open(&input)
                .map_err(|e| format!("cannot open input file {}: {e}", input.display()))?;
            let pass = password("Encryption passphrase (share separately): ")?;
            atomic_output(&output, |temporary| {
                encrypt_file(&mut source, temporary, &pass).map_err(|e| e.to_string())
            })?;
            println!("Encrypted file written to {}. Share the passphrase through a different channel.", output.display());
        }
        Command::Decrypt { input, output } => {
            let mut source = fs::File::open(&input)
                .map_err(|e| format!("cannot open encrypted file {}: {e}", input.display()))?;
            let pass = password("Decryption passphrase: ")?;
            atomic_output(&output, |temporary| {
                decrypt_file(&mut source, temporary, &pass).map_err(|e| e.to_string())
            })?;
            println!("Decrypted file written to {}", output.display());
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
