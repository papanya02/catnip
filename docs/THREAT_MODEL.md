# Threat Model

**Status: initial design.**

## Assets

- Master password and recovery material.
- Vault master key and derived data keys.
- Plaintext passwords, notes, API tokens, SSH credentials and attachments.
- Device private identity keys.
- Encrypted vault objects and revision history.
- Device authorization and synchronization state.

## Adversaries

- Attacker who steals a locked device or local database.
- Malicious or compromised synchronization server.
- Network attacker observing or modifying traffic.
- Malicious synchronization payload or malformed file.
- Unauthorized or revoked device.
- Malware running as the local user.
- Attacker exploiting weak master passwords.
- Malicious update or compromised dependency.

## Intended mitigations

| Threat | Intended mitigation |
|---|---|
| Database theft | Client-side AEAD encryption |
| Malicious server | End-to-end encrypted objects; authenticated transport |
| Network modification | TLS; optional authenticated peer sessions |
| Ciphertext tampering | AEAD authentication and strict parsing |
| Weak password | Argon2id with measured parameters |
| Concurrent edits | Preserve both revisions; explicit conflict resolution |
| Unauthorized device | Explicit pairing approval and server-side authorization |
| Replay/duplicate upload | Idempotency keys, revision checks and authenticated request context |
| Oversized payload | Strict limits before allocation and processing |
| Secret leakage | Redacted logs, no secret CLI args, protected clipboard best effort |

## Out of scope / residual risks

A compromised unlocked endpoint can read plaintext. No client-side encryption protects against malware with access to the unlocked process. Metadata such as IP addresses, timing and ciphertext sizes may remain visible. Revocation cannot erase ciphertext or plaintext already copied by a formerly authorized device. Secure deletion on SSDs cannot be guaranteed by ordinary file deletion.

## LOOM-specific risks

LOOM/NEXUS 0.2 is an experimental prototype. Its current plaintext key-file storage, limited session lifecycle, single TCP workflow and missing revocation/replay semantics prevent treating it as production device infrastructure. See [LOOM compatibility review](LOOM_COMPATIBILITY.md).
