use std::io::{Read, Write};

use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305, XNonce,
};
use rand::{rngs::OsRng, RngCore};
use zeroize::Zeroizing;

use crate::crypto::{derive_key, CryptoError};

const MAGIC: &[u8; 12] = b"CATNIP-FILE\x01";
const SALT_LEN: usize = 16;
const NONCE_PREFIX_LEN: usize = 16;
const KEY_LEN: usize = 32;
const CHUNK_SIZE: usize = 64 * 1024;
const TAG_LEN: usize = 16;
const FILE_AAD: &[u8] = b"CATNIP-FILE\0v1";

fn chunk_nonce(prefix: &[u8; NONCE_PREFIX_LEN], counter: u64) -> [u8; 24] {
    let mut nonce = [0u8; 24];
    nonce[..NONCE_PREFIX_LEN].copy_from_slice(prefix);
    nonce[NONCE_PREFIX_LEN..].copy_from_slice(&counter.to_le_bytes());
    nonce
}

fn chunk_aad(counter: u64, final_chunk: bool) -> Vec<u8> {
    let mut aad = Vec::with_capacity(FILE_AAD.len() + 9);
    aad.extend_from_slice(FILE_AAD);
    aad.extend_from_slice(&counter.to_le_bytes());
    aad.push(u8::from(final_chunk));
    aad
}

/// Encrypts a file-like stream in independently authenticated 64 KiB chunks.
/// The caller must write to a temporary destination and publish it only on success.
pub fn encrypt_file<R: Read, W: Write>(
    mut reader: R,
    mut writer: W,
    password: &str,
) -> Result<(), CryptoError> {
    if password.len() < 12 {
        return Err(CryptoError::WeakFilePassword);
    }

    let mut salt = [0u8; SALT_LEN];
    let mut nonce_prefix = [0u8; NONCE_PREFIX_LEN];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce_prefix);

    let key = derive_key(password, &salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(key.as_ref())
        .map_err(|_| CryptoError::KeyDerivation)?;

    writer.write_all(MAGIC)?;
    writer.write_all(&salt)?;
    writer.write_all(&nonce_prefix)?;

    let mut buffer = Zeroizing::new([0u8; CHUNK_SIZE]);
    let mut counter = 0u64;
    loop {
        let mut filled = 0usize;
        while filled < CHUNK_SIZE {
            let count = reader.read(&mut buffer[filled..])?;
            if count == 0 {
                break;
            }
            filled += count;
        }

        if filled == 0 {
            let nonce = chunk_nonce(&nonce_prefix, counter);
            let aad = chunk_aad(counter, true);
            let ciphertext = cipher
                .encrypt(XNonce::from_slice(&nonce), Payload { msg: &[], aad: &aad })
                .map_err(|_| CryptoError::AuthenticationFailed)?;
            writer.write_all(&[1])?;
            writer.write_all(&(ciphertext.len() as u32).to_le_bytes())?;
            writer.write_all(&ciphertext)?;
            break;
        }

        let nonce = chunk_nonce(&nonce_prefix, counter);
        let aad = chunk_aad(counter, false);
        let ciphertext = cipher
            .encrypt(
                XNonce::from_slice(&nonce),
                Payload { msg: &buffer[..filled], aad: &aad },
            )
            .map_err(|_| CryptoError::AuthenticationFailed)?;
        writer.write_all(&[0])?;
        writer.write_all(&(ciphertext.len() as u32).to_le_bytes())?;
        writer.write_all(&ciphertext)?;

        counter = counter.checked_add(1).ok_or(CryptoError::FileTooLarge)?;
        if filled < CHUNK_SIZE {
            let nonce = chunk_nonce(&nonce_prefix, counter);
            let aad = chunk_aad(counter, true);
            let ciphertext = cipher
                .encrypt(XNonce::from_slice(&nonce), Payload { msg: &[], aad: &aad })
                .map_err(|_| CryptoError::AuthenticationFailed)?;
            writer.write_all(&[1])?;
            writer.write_all(&(ciphertext.len() as u32).to_le_bytes())?;
            writer.write_all(&ciphertext)?;
            break;
        }
    }

    writer.flush()?;
    Ok(())
}

/// Decrypts and authenticates a CATNIP file stream.
/// The caller must use a temporary destination because a late authentication
/// failure can occur after earlier chunks have been written.
pub fn decrypt_file<R: Read, W: Write>(
    mut reader: R,
    mut writer: W,
    password: &str,
) -> Result<(), CryptoError> {
    if password.len() < 12 {
        return Err(CryptoError::WeakFilePassword);
    }

    let mut magic = [0u8; 12];
    reader.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(CryptoError::InvalidFileFormat);
    }

    let mut salt = [0u8; SALT_LEN];
    let mut nonce_prefix = [0u8; NONCE_PREFIX_LEN];
    reader.read_exact(&mut salt)?;
    reader.read_exact(&mut nonce_prefix)?;

    let key = derive_key(password, &salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(key.as_ref())
        .map_err(|_| CryptoError::KeyDerivation)?;
    let mut counter = 0u64;

    loop {
        let mut flag = [0u8; 1];
        if reader.read(&mut flag)? == 0 {
            return Err(CryptoError::InvalidFileFormat);
        }
        let mut length_bytes = [0u8; 4];
        reader.read_exact(&mut length_bytes)?;
        let length = u32::from_le_bytes(length_bytes) as usize;
        let final_chunk = match flag[0] {
            0 if (TAG_LEN + 1..=CHUNK_SIZE + TAG_LEN).contains(&length) => false,
            1 if length == TAG_LEN => true,
            _ => return Err(CryptoError::InvalidFileFormat),
        };

        let mut ciphertext = vec![0u8; length];
        reader.read_exact(&mut ciphertext)?;
        let nonce = chunk_nonce(&nonce_prefix, counter);
        let aad = chunk_aad(counter, final_chunk);
        let plaintext = Zeroizing::new(
            cipher
                .decrypt(
                    XNonce::from_slice(&nonce),
                    Payload { msg: &ciphertext, aad: &aad },
                )
                .map_err(|_| CryptoError::AuthenticationFailed)?,
        );

        if final_chunk {
            if !plaintext.is_empty() {
                return Err(CryptoError::InvalidFileFormat);
            }
            let mut trailing = [0u8; 1];
            if reader.read(&mut trailing)? != 0 {
                return Err(CryptoError::InvalidFileFormat);
            }
            writer.flush()?;
            return Ok(());
        }

        if plaintext.is_empty() || plaintext.len() > CHUNK_SIZE {
            return Err(CryptoError::InvalidFileFormat);
        }
        writer.write_all(&plaintext)?;
        counter = counter.checked_add(1).ok_or(CryptoError::FileTooLarge)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const PASSWORD: &str = "correct horse battery staple";

    fn round_trip(input: &[u8]) {
        let mut encrypted = Vec::new();
        encrypt_file(Cursor::new(input), &mut encrypted, PASSWORD).unwrap();
        assert!(!encrypted.windows(input.len().min(32)).any(|w| w == input.get(..input.len().min(32)).unwrap_or(&[])) || input.is_empty());
        let mut decrypted = Vec::new();
        decrypt_file(Cursor::new(encrypted), &mut decrypted, PASSWORD).unwrap();
        assert_eq!(decrypted, input);
    }

    #[test]
    fn round_trips_empty_small_and_multi_chunk_files() {
        round_trip(b"");
        round_trip(b"private note\n");
        round_trip(&vec![0x5a; CHUNK_SIZE * 2 + 137]);
    }

    #[test]
    fn rejects_wrong_password_and_tampering() {
        let mut encrypted = Vec::new();
        encrypt_file(Cursor::new(b"secret bytes"), &mut encrypted, PASSWORD).unwrap();
        let mut output = Vec::new();
        assert!(matches!(
            decrypt_file(Cursor::new(encrypted.clone()), &mut output, "another valid password"),
            Err(CryptoError::AuthenticationFailed)
        ));
        let last = encrypted.len() - 1;
        encrypted[last] ^= 0x80;
        assert!(decrypt_file(Cursor::new(encrypted), &mut Vec::new(), PASSWORD).is_err());
    }

    #[test]
    fn rejects_truncated_stream_and_weak_password() {
        let mut encrypted = Vec::new();
        encrypt_file(Cursor::new(b"secret bytes"), &mut encrypted, PASSWORD).unwrap();
        encrypted.pop();
        assert!(decrypt_file(Cursor::new(encrypted), &mut Vec::new(), PASSWORD).is_err());
        assert!(matches!(
            encrypt_file(Cursor::new(b"data"), &mut Vec::new(), "short"),
            Err(CryptoError::WeakFilePassword)
        ));
    }
}
