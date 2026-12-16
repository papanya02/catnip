# Cryptographic Design

**Status: proposed format. No cryptographic code has been implemented or audited.**

## Algorithms under consideration

- Password KDF: Argon2id.
- Key derivation: HKDF-SHA-256 with explicit domain separation.
- Authenticated encryption: XChaCha20-Poly1305.
- Randomness: operating-system-backed cryptographically secure RNG.
- Sensitive buffer handling: `zeroize` / `secrecy` where practical.

Exact crate versions and parameters must be reviewed against current advisories and measured on modest hardware before implementation.

## Vault creation

1. Generate a unique random KDF salt.
2. Select versioned Argon2id parameters and benchmark them on modest hardware.
3. Derive a KEK from the master password and salt.
4. Generate a random VMK using the OS CSPRNG.
5. Wrap the VMK using AEAD; authenticate the vault format version, KDF identifier and parameters as associated data.
6. Derive or generate domain-separated data keys from the VMK.
7. Persist only the versioned header and encrypted payloads.

## Unlock

1. Parse and validate the bounded versioned header.
2. Reject unknown mandatory algorithms or unsupported format versions.
3. Derive the KEK from the supplied password.
4. Authenticate and unwrap the VMK.
5. Treat any authentication failure as an unlock failure.
6. Keep decrypted key material only for the lifetime of the unlocked session, with best-effort zeroization on lock.

## Object encryption

Every encrypted object must identify its format and algorithm. Associated data should bind the object type, vault identifier, object identifier, revision and format version where applicable. Nonces must never be reused with the same key.

## File encryption

Large files require bounded-memory chunked AEAD with authenticated chunk indexes, total size and finalization metadata. A partially authenticated file must never be exposed as a successful plaintext export. This design needs a dedicated reviewed format and test vectors before implementation.

## Recovery

Recovery must use independently generated high-entropy material or a carefully reviewed multi-device mechanism. The server must not have a hidden recovery password. Losing both the master password and recovery material must be treated as permanent loss of access.

## No custom cryptography

CATNIP will compose established libraries and documented standards. It will not invent ciphers, KDFs, key exchanges or protocol handshakes.
