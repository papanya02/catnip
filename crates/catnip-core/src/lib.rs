//! CATNIP's local encrypted-vault core.
//!
//! The on-disk format is a versioned JSON envelope. Plaintext is only held in
//! memory while a command is running; callers should avoid logging secrets.

mod crypto;
mod file_crypto;
mod model;

pub use crypto::{decrypt_vault, encrypt_vault, generate_password, CryptoError, FORMAT_VERSION};
pub use file_crypto::{decrypt_file, encrypt_file};
pub use model::{Entry, VaultData};

