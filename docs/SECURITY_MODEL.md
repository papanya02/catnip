# Security Model

**Status: design target, not an implementation claim.**

## Security objectives

- Keep vault plaintext and decryption keys on authorized client devices.
- Protect stored vault data with authenticated encryption.
- Make offline local use possible.
- Ensure the synchronization server cannot decrypt vault objects.
- Keep device identity, transport keys and vault keys separate.
- Detect tampering, malformed formats and incompatible cryptographic versions.
- Avoid secret leakage through logs, command-line arguments, crash reports and temporary files.

## Key hierarchy target

- Master password: user knowledge factor; never stored or transmitted.
- KDF salt and parameters: public, versioned vault-header data.
- Password-derived key-encryption key (KEK): derived with Argon2id.
- Vault master key (VMK): random key wrapped by the KEK.
- Data-encryption keys: domain-separated keys derived from the VMK using HKDF or independently random/wrapped keys.
- Device identity keys: local signing identity, not a vault encryption key.
- LOOM session keys: ephemeral communication keys, not storage keys.
- Recovery material: independent high-entropy material with an explicit recovery format.

## Encryption requirements

Use a maintained AEAD implementation (planned: XChaCha20-Poly1305) with unique nonces, authenticated associated data, explicit algorithm identifiers and versioned serialization. Authentication failure must fail closed. No unauthenticated fallback is allowed.

## Server-visible metadata

Zero knowledge does not mean metadata-free. Depending on the final protocol, the server may observe account/vault routing identifiers, device public identifiers, ciphertext sizes, request times, sync frequency, IP addresses and network timing. CATNIP must document the exact leakage before a production sync release.

## Memory and endpoint limitations

Zeroization can reduce exposure but cannot guarantee removal of every copy made by compilers, allocators, operating systems, swap, crash dumps or malicious processes. A compromised unlocked endpoint can access plaintext. Clipboard clearing is best effort and cannot defeat clipboard managers or screenshots.

## Implementation status

No security property in this document should be treated as currently implemented. The first release gate requires code review, negative tests, fuzzing of parsers and an independent security review before making strong production claims.
