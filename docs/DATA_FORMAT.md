# Data Format

**Status: proposed; no stable serialized format exists yet.**

## Requirements

- Explicit format version.
- Explicit algorithm identifiers.
- Bounded header and payload sizes.
- Strict parsing and rejection of unknown mandatory fields/algorithms.
- Authenticated metadata using AEAD associated data.
- No plaintext sensitive fields in persistent local metadata.
- Forward-compatible migration rules.

## Planned logical model

Vaults contain typed entries, folders, tags, attachments, device records and immutable revisions. Sensitive entry fields and attachment metadata are encrypted in object payloads. The server receives opaque object identifiers and ciphertext only, plus the operational metadata required for routing and revision tracking.

## Migration policy

Never silently downgrade an encrypted format or re-encrypt user data during a read. Format migration must be explicit, transactional, backed up and tested against fixtures. Unknown mandatory formats must fail closed without modifying stored data.
