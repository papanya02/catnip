# CATNIP

**Everything private. Everywhere.**

CATNIP is a local-first encrypted vault for passwords, developer secrets, secure notes, SSH credentials and private files. It is designed to work without an account, mandatory cloud service or network connection.

> **Development status: architecture and repository foundation. Not a usable release.**
>
> This repository currently contains the initial product/security documentation. The desktop client, CLI, local vault engine, cryptographic implementation, synchronization service and LOOM adapter have not yet been implemented. Do not store real credentials in CATNIP until a tested release is explicitly announced.

## Principles

- Local-first and offline-capable.
- Client-side encryption before persistence or synchronization.
- No mandatory account, cloud, telemetry or advertising.
- Separate vault-at-rest cryptography from communication security.
- Reuse established cryptographic libraries; do not invent primitives.
- Transparent security claims and limitations.

## Planned components

| Component | Responsibility | Status |
|---|---|---|
| `catnip-crypto` | Argon2id, key hierarchy, authenticated encryption | Planned |
| `catnip-model` | Versioned vault and entry contracts | Planned |
| `catnip-core` | Vault lifecycle and business logic | Planned |
| `catnip-storage` | Encrypted local persistence and migrations | Planned |
| `catnip-sync` | Offline queue, revisions and conflict handling | Planned |
| `catnip-loom` | Optional LOOM identity/session adapter | Review required |
| `catnip-cli` | Native terminal client | Planned |
| Desktop | Tauri 2 + React + TypeScript | Planned |
| Server | Axum API storing opaque ciphertext | Planned |

## Security boundary

CATNIP vault encryption protects data at rest and in exported/synchronized objects. LOOM, if and when it is safe to integrate, protects authenticated peer communication. Neither layer substitutes for the other.

The server is intended to store ciphertext and limited operational metadata only. It must never receive the master password, vault master key, plaintext entries or private device keys.

See:
- [Architecture](docs/ARCHITECTURE.md)
- [Security model](docs/SECURITY_MODEL.md)
- [Cryptographic design](docs/CRYPTOGRAPHY.md)
- [Threat model](docs/THREAT_MODEL.md)
- [LOOM compatibility and security review](docs/LOOM_COMPATIBILITY.md)
- [Synchronization protocol](docs/SYNC_PROTOCOL.md)
- [Data format](docs/DATA_FORMAT.md)
- [Roadmap](docs/ROADMAP.md)

## License

CATNIP is licensed under Apache-2.0. See [LICENSE](LICENSE).

## Safety notice

CATNIP is not independently audited. No production security guarantee is made. The documents describe intended architecture, not proof that the described controls exist in executable code.
