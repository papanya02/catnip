# Security model

**Status: experimental local implementation with significant roadmap gaps.**

## Security objectives

- Keep vault plaintext and decryption keys on the local client.
- Protect stored vault data with authenticated encryption.
- Make offline local use possible.
- Ensure a future synchronization server cannot decrypt vault objects.
- Keep device identity, transport keys and vault keys separate.
- Detect tampering, malformed formats and incompatible cryptographic versions.
- Avoid secret leakage through logs, command-line arguments, crash reports and temporary files.

## Current implementation

- Local encrypted vault using Argon2id and XChaCha20-Poly1305.
- Random salt and nonce for each save.
- Strict version and algorithm/KDF parameter checks.
- Bounded envelope parsing and a plaintext size limit.
- Zeroizing wrappers for derived keys, decrypted plaintext and in-memory entry values.
- Secret-bearing model types do not implement `Debug`.
- Atomic file replacement; Unix directory/file permissions are restricted to 0700/0600.
- CLI and desktop local CRUD flows.

These are implementation facts, not proof of resistance to a compromised endpoint or independent security certification.

## Not implemented

- Separate random vault master key (VMK) wrapped by a password-derived key-encryption key (KEK).
- HKDF-derived data keys and per-object encryption.
- Remote sync/server, device identity/pairing/revocation and recovery.
- Encrypted attachments and chunked authenticated file format.
- Clipboard protections, configurable auto-lock and secure recovery workflows.
- LOOM transport integration.

## Key hierarchy target

- Master password: user knowledge factor; never stored or transmitted.
- KDF salt and parameters: public, versioned vault-header data.
- Password-derived KEK: derived with Argon2id.
- VMK: random key wrapped by the KEK.
- Data-encryption keys: domain-separated keys derived from the VMK.
- Device identity keys: local signing identity, not a vault encryption key.
- LOOM session keys: ephemeral communication keys, not storage keys.
- Recovery material: independent high-entropy material with an explicit recovery format.

## Server-visible metadata

A future zero-knowledge server may still observe account/vault routing identifiers, device public identifiers, ciphertext sizes, request times, sync frequency, IP addresses and network timing. The exact leakage must be documented before sync release.

## Memory and endpoint limitations

Zeroization can reduce exposure but cannot guarantee removal of every copy made by compilers, allocators, operating systems, swap, crash dumps or malicious processes. A compromised unlocked endpoint can access plaintext. The desktop UI receives a JavaScript string when a secret is revealed. The CLI `get` command prints the requested value to stdout. Clipboard clearing, when added, will be best effort.

## Release gate

Before production use: code review, negative/property-based tests, parser fuzzing, dependency/license/advisory audit, cross-platform testing and an independent security review are required.
