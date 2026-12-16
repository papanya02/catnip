use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305, XNonce,
};
use rand::{rngs::OsRng, seq::SliceRandom, Rng, RngCore};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use zeroize::Zeroizing;

use crate::VaultData;

/// Current vault envelope format. Changes require an explicit migration path.
pub const FORMAT_VERSION: u32 = 2;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
pub(crate) const KEY_LEN: usize = 32;
const MEMORY_KIB: u32 = 64 * 1024;
const ITERATIONS: u32 = 3;
const LANES: u32 = 1;
const AAD_V1: &[u8] = b"CATNIP-VAULT\0v1";
const AAD_V2: &[u8] = b"CATNIP-VAULT\0v2";
const KEY_WRAP_AAD: &[u8] = b"CATNIP-VMK-WRAP\0v2";
const MAX_PLAINTEXT_SIZE: usize = 16 * 1024 * 1024;
const MAX_ENVELOPE_SIZE: usize = 24 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("unsupported vault format version: {0}")]
    UnsupportedVersion(u32),
    #[error("invalid encrypted vault encoding")]
    InvalidEncoding,
    #[error("vault data exceeds the supported size limit")]
    VaultTooLarge,
    #[error("vault authentication failed (wrong password or damaged file)")]
    AuthenticationFailed,
    #[error("could not serialize vault: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("key derivation failed")]
    KeyDerivation,
    #[error("password length must be between 12 and 128 characters")]
    InvalidPasswordLength,
    #[error("file encryption passphrase must be at least 12 bytes")]
    WeakFilePassword,
    #[error("invalid or truncated CATNIP encrypted file")]
    InvalidFileFormat,
    #[error("file is too large to represent safely")]
    FileTooLarge,
    #[error("file encryption I/O failed: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    format: String,
    version: u32,
    kdf: KdfHeader,
    cipher: CipherHeader,
    salt: String,
    nonce: String,
    ciphertext: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key_nonce: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wrapped_key: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct KdfHeader {
    name: String,
    memory_kib: u32,
    iterations: u32,
    lanes: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct CipherHeader {
    name: String,
}

pub(crate) fn derive_key(password: &str, salt: &[u8]) -> Result<Zeroizing<[u8; KEY_LEN]>, CryptoError> {
    let params = Params::new(MEMORY_KIB, ITERATIONS, LANES, Some(KEY_LEN))
        .map_err(|_| CryptoError::KeyDerivation)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    argon.hash_password_into(password.as_bytes(), salt, key.as_mut())
        .map_err(|_| CryptoError::KeyDerivation)?;
    Ok(key)
}

/// Generates a password using the operating system CSPRNG.
/// The result always contains at least one character from each character class.
pub fn generate_password(length: usize) -> Result<String, CryptoError> {
    if !(12..=128).contains(&length) {
        return Err(CryptoError::InvalidPasswordLength);
    }
    const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz";
    const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
    const DIGITS: &[u8] = b"23456789";
    const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{}:,.?";
    const ALL: &[u8] = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789!@#$%^&*()-_=+[]{}:,.?";
    let mut rng = OsRng;
    let mut output = Vec::with_capacity(length);
    for class in [LOWER, UPPER, DIGITS, SYMBOLS] {
        output.push(class[rng.gen_range(0..class.len())]);
    }
    for _ in 4..length {
        output.push(ALL[rng.gen_range(0..ALL.len())]);
    }
    output.shuffle(&mut rng);
    String::from_utf8(output).map_err(|_| CryptoError::InvalidEncoding)
}

/// Encrypts a vault using Argon2id and XChaCha20-Poly1305.
/// A fresh random salt and nonce are generated for every save.
pub fn encrypt_vault(data: &VaultData, password: &str) -> Result<Vec<u8>, CryptoError> {
    let mut salt = [0u8; SALT_LEN];
    let mut data_nonce = [0u8; NONCE_LEN];
    let mut key_nonce = [0u8; NONCE_LEN];
    let mut vmk = Zeroizing::new([0u8; KEY_LEN]);
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut data_nonce);
    OsRng.fill_bytes(&mut key_nonce);
    OsRng.fill_bytes(vmk.as_mut());

    // The password-derived KEK only wraps a random VMK. Vault data is
    // encrypted independently with the VMK. This separates password-derived
    // wrapping keys from the vault's data-encryption key.
    let kek = derive_key(password, &salt)?;
    let wrapping_cipher = XChaCha20Poly1305::new_from_slice(kek.as_ref())
        .map_err(|_| CryptoError::KeyDerivation)?;
    let wrapped_key = wrapping_cipher
        .encrypt(
            XNonce::from_slice(&key_nonce),
            Payload { msg: vmk.as_ref(), aad: KEY_WRAP_AAD },
        )
        .map_err(|_| CryptoError::AuthenticationFailed)?;

    let data_cipher = XChaCha20Poly1305::new_from_slice(vmk.as_ref())
        .map_err(|_| CryptoError::KeyDerivation)?;
    let plaintext = Zeroizing::new(serde_json::to_vec(data)?);
    if plaintext.len() > MAX_PLAINTEXT_SIZE {
        return Err(CryptoError::VaultTooLarge);
    }
    let ciphertext = data_cipher
        .encrypt(
            XNonce::from_slice(&data_nonce),
            Payload { msg: plaintext.as_slice(), aad: AAD_V2 },
        )
        .map_err(|_| CryptoError::AuthenticationFailed)?;

    let envelope = Envelope {
        format: "catnip-vault".into(),
        version: FORMAT_VERSION,
        kdf: KdfHeader { name: "argon2id".into(), memory_kib: MEMORY_KIB, iterations: ITERATIONS, lanes: LANES },
        cipher: CipherHeader { name: "xchacha20-poly1305".into() },
        salt: B64.encode(salt),
        nonce: B64.encode(data_nonce),
        ciphertext: B64.encode(ciphertext),
        key_nonce: Some(B64.encode(key_nonce)),
        wrapped_key: Some(B64.encode(wrapped_key)),
    };
    Ok(serde_json::to_vec_pretty(&envelope)?)
}

/// Authenticates and decrypts a vault. Authentication errors intentionally do
/// not reveal whether the password was wrong or the ciphertext was modified.
pub fn decrypt_vault(bytes: &[u8], password: &str) -> Result<VaultData, CryptoError> {
    if bytes.len() > MAX_ENVELOPE_SIZE {
        return Err(CryptoError::VaultTooLarge);
    }
    let envelope: Envelope = serde_json::from_slice(bytes).map_err(|_| CryptoError::InvalidEncoding)?;
    if envelope.format != "catnip-vault" {
        return Err(CryptoError::InvalidEncoding);
    }
    if !matches!(envelope.version, 1 | FORMAT_VERSION) {
        return Err(CryptoError::UnsupportedVersion(envelope.version));
    }
    if envelope.kdf.name != "argon2id"
        || envelope.kdf.memory_kib != MEMORY_KIB
        || envelope.kdf.iterations != ITERATIONS
        || envelope.kdf.lanes != LANES
        || envelope.cipher.name != "xchacha20-poly1305"
    {
        return Err(CryptoError::InvalidEncoding);
    }

    let salt = B64.decode(envelope.salt).map_err(|_| CryptoError::InvalidEncoding)?;
    let nonce = B64.decode(envelope.nonce).map_err(|_| CryptoError::InvalidEncoding)?;
    let ciphertext = B64.decode(envelope.ciphertext).map_err(|_| CryptoError::InvalidEncoding)?;
    if salt.len() != SALT_LEN || nonce.len() != NONCE_LEN || ciphertext.len() > MAX_PLAINTEXT_SIZE + 16 {
        return Err(CryptoError::InvalidEncoding);
    }

    let plaintext = if envelope.version == 1 {
        // Backward-compatible read path for the original direct-password format.
        let key = derive_key(password, &salt)?;
        let cipher = XChaCha20Poly1305::new_from_slice(key.as_ref())
            .map_err(|_| CryptoError::KeyDerivation)?;
        Zeroizing::new(
            cipher.decrypt(
                XNonce::from_slice(&nonce),
                Payload { msg: &ciphertext, aad: AAD_V1 },
            ).map_err(|_| CryptoError::AuthenticationFailed)?,
        )
    } else {
        let key_nonce = B64.decode(envelope.key_nonce.ok_or(CryptoError::InvalidEncoding)?)
            .map_err(|_| CryptoError::InvalidEncoding)?;
        let wrapped_key = B64.decode(envelope.wrapped_key.ok_or(CryptoError::InvalidEncoding)?)
            .map_err(|_| CryptoError::InvalidEncoding)?;
        if key_nonce.len() != NONCE_LEN || wrapped_key.len() != KEY_LEN + 16 {
            return Err(CryptoError::InvalidEncoding);
        }

        let kek = derive_key(password, &salt)?;
        let wrapping_cipher = XChaCha20Poly1305::new_from_slice(kek.as_ref())
            .map_err(|_| CryptoError::KeyDerivation)?;
        let unwrapped = Zeroizing::new(
            wrapping_cipher.decrypt(
                XNonce::from_slice(&key_nonce),
                Payload { msg: &wrapped_key, aad: KEY_WRAP_AAD },
            ).map_err(|_| CryptoError::AuthenticationFailed)?,
        );
        if unwrapped.len() != KEY_LEN {
            return Err(CryptoError::InvalidEncoding);
        }
        let mut vmk = Zeroizing::new([0u8; KEY_LEN]);
        vmk.copy_from_slice(&unwrapped);

        let data_cipher = XChaCha20Poly1305::new_from_slice(vmk.as_ref())
            .map_err(|_| CryptoError::KeyDerivation)?;
        Zeroizing::new(
            data_cipher.decrypt(
                XNonce::from_slice(&nonce),
                Payload { msg: &ciphertext, aad: AAD_V2 },
            ).map_err(|_| CryptoError::AuthenticationFailed)?,
        )
    };
    serde_json::from_slice(&plaintext).map_err(CryptoError::Serialization)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_password_has_requested_length_and_all_classes() {
        let password = generate_password(32).unwrap();
        assert_eq!(password.len(), 32);
        assert!(password.bytes().any(|b| b.is_ascii_lowercase()));
        assert!(password.bytes().any(|b| b.is_ascii_uppercase()));
        assert!(password.bytes().any(|b| b.is_ascii_digit()));
        assert!(password.bytes().any(|b| !b.is_ascii_alphanumeric()));
    }

    #[test]
    fn generated_password_rejects_unsafe_lengths() {
        assert!(matches!(generate_password(11), Err(CryptoError::InvalidPasswordLength)));
        assert!(matches!(generate_password(129), Err(CryptoError::InvalidPasswordLength)));
    }

    #[test]
    fn encrypted_round_trip() {
        let mut data = VaultData::default();
        data.insert("mail".into(), "correct horse battery staple".into());
        let encrypted = encrypt_vault(&data, "a long master password").unwrap();
        assert!(!String::from_utf8_lossy(&encrypted).contains("correct horse"));
        assert!(decrypt_vault(&encrypted, "a long master password").unwrap() == data);
    }

    fn encrypt_legacy_v1(data: &VaultData, password: &str) -> Vec<u8> {
        let mut salt = [0u8; SALT_LEN];
        let mut nonce = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut salt);
        OsRng.fill_bytes(&mut nonce);
        let key = derive_key(password, &salt).unwrap();
        let cipher = XChaCha20Poly1305::new_from_slice(key.as_ref()).unwrap();
        let plaintext = Zeroizing::new(serde_json::to_vec(data).unwrap());
        let ciphertext = cipher.encrypt(
            XNonce::from_slice(&nonce),
            Payload { msg: plaintext.as_slice(), aad: AAD_V1 },
        ).unwrap();
        serde_json::to_vec(&Envelope {
            format: "catnip-vault".into(),
            version: 1,
            kdf: KdfHeader { name: "argon2id".into(), memory_kib: MEMORY_KIB, iterations: ITERATIONS, lanes: LANES },
            cipher: CipherHeader { name: "xchacha20-poly1305".into() },
            salt: B64.encode(salt),
            nonce: B64.encode(nonce),
            ciphertext: B64.encode(ciphertext),
            key_nonce: None,
            wrapped_key: None,
        }).unwrap()
    }

    #[test]
    fn legacy_v1_vaults_remain_readable_for_migration() {
        let mut data = VaultData::default();
        data.insert("legacy".into(), "still readable".into());
        let legacy = encrypt_legacy_v1(&data, "correct password");
        assert_eq!(decrypt_vault(&legacy, "correct password").unwrap(), data);
    }

    #[test]
    fn new_vaults_use_wrapped_vmk_format_v2() {
        let encrypted = encrypt_vault(&VaultData::default(), "correct password").unwrap();
        let envelope: Envelope = serde_json::from_slice(&encrypted).unwrap();
        assert_eq!(envelope.version, 2);
        assert!(envelope.key_nonce.is_some());
        assert!(envelope.wrapped_key.is_some());
        assert!(decrypt_vault(&encrypted, "correct password").is_ok());
    }

    #[test]
    fn wrong_password_is_rejected() {
        let encrypted = encrypt_vault(&VaultData::default(), "correct password").unwrap();
        assert!(matches!(decrypt_vault(&encrypted, "wrong password"), Err(CryptoError::AuthenticationFailed)));
    }

    #[test]
    fn tampering_is_rejected() {
        let mut encrypted = encrypt_vault(&VaultData::default(), "correct password").unwrap();
        let envelope: serde_json::Value = serde_json::from_slice(&encrypted).unwrap();
        let marker = envelope["ciphertext"].as_str().unwrap().as_bytes().to_vec();
        let position = encrypted.windows(marker.len()).position(|w| w == marker).unwrap();
        encrypted[position] ^= 1;
        assert!(decrypt_vault(&encrypted, "correct password").is_err());
    }

    #[test]
    fn malformed_envelope_is_rejected() {
        assert!(matches!(decrypt_vault(b"not a vault", "password"), Err(CryptoError::InvalidEncoding)));
    }

    #[test]
    fn unsupported_version_is_rejected_before_decryption() {
        let encrypted = encrypt_vault(&VaultData::default(), "correct password").unwrap();
        let mut envelope: serde_json::Value = serde_json::from_slice(&encrypted).unwrap();
        envelope["version"] = serde_json::json!(FORMAT_VERSION + 1);
        let bytes = serde_json::to_vec(&envelope).unwrap();
        assert!(matches!(decrypt_vault(&bytes, "correct password"), Err(CryptoError::UnsupportedVersion(_))));
    }

    #[test]
    fn oversized_envelope_is_rejected_before_parsing() {
        let bytes = vec![0u8; MAX_ENVELOPE_SIZE + 1];
        assert!(matches!(decrypt_vault(&bytes, "password"), Err(CryptoError::VaultTooLarge)));
    }

    #[test]
    fn kdf_parameters_cannot_be_downgraded() {
        let encrypted = encrypt_vault(&VaultData::default(), "correct password").unwrap();
        let mut envelope: serde_json::Value = serde_json::from_slice(&encrypted).unwrap();
        envelope["kdf"]["memory_kib"] = serde_json::json!(1024);
        let bytes = serde_json::to_vec(&envelope).unwrap();
        assert!(matches!(decrypt_vault(&bytes, "correct password"), Err(CryptoError::InvalidEncoding)));
    }
}
