# Contributing

CATNIP is in its architecture and foundation stage. Contributions should preserve its local-first and zero-knowledge goals.

## Before contributing

1. Read [Architecture](docs/ARCHITECTURE.md).
2. Read [Security model](docs/SECURITY_MODEL.md) and [Threat model](docs/THREAT_MODEL.md).
3. For cryptographic changes, read [Cryptographic design](docs/CRYPTOGRAPHY.md).
4. Never submit real secrets, credentials or private keys.

## Engineering rules

- Do not implement custom cryptographic primitives.
- Do not log plaintext secrets, passwords, keys or decrypted payloads.
- Do not silently overwrite concurrent revisions.
- Do not add a mandatory cloud dependency.
- Keep cryptography, persistence, synchronization and UI independently testable.
- Document security limitations and metadata leakage.
- Preserve third-party license notices.

## Development workflow

The Rust workspace and build instructions will be added with the first executable implementation. Until then, architecture documents are proposals and must not be mistaken for implemented behavior.
