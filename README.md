# CATNIP

**Everything private. Everywhere.**

CATNIP is a local-first encrypted vault. This branch contains the first executable vertical slice: a Rust library for authenticated vault encryption and a terminal client for managing named secrets.

> **Status: early local MVP.** The CLI and local encrypted file format are implemented, but this is not an audited password manager and is not yet the complete cross-platform product. Do not use it as the sole storage for irreplaceable credentials.

## What works in this branch

- Create an encrypted local vault.
- Add/replace, retrieve, list and delete named secrets.
- Argon2id key derivation (64 MiB, 3 iterations, 1 lane).
- XChaCha20-Poly1305 authenticated encryption with fresh random salt and nonce per save.
- Versioned JSON envelope; algorithm parameters are checked when opening.
- Hidden prompts for master passwords and secret values.
- Unix vault directory/file permissions are restricted to 0700/0600.
- Automated Rust CI for formatting, Clippy and tests.

## Quick start

Requires a current stable Rust toolchain.

    cargo build --release
    cargo run --release -- init
    cargo run --release -- put email
    cargo run --release -- get email
    cargo run --release -- list
    cargo run --release -- delete email

The default file is ~/.local/share/catnip/vault.catnip. Pass --vault /absolute/path/to/file before the subcommand to choose another location. Secret values are prompted interactively and are not placed in shell history.

## Workspace

- crates/catnip-core — encrypted envelope and vault data model.
- crates/catnip-cli — terminal application.
- docs/ — architecture, cryptographic design, threat model, format, sync and LOOM review.

## Security boundary and limitations

The server, synchronization, attachments, device management, desktop UI and LOOM transport are not implemented in this branch. The current CLI keeps decrypted data in process memory and prints requested values to stdout. The master password cannot be recovered if lost. Back up the encrypted vault file.

CATNIP is not independently audited. Do not treat this early MVP as a production-grade password manager. Report vulnerabilities privately as described in SECURITY.md.

## Design documents

- Architecture: docs/ARCHITECTURE.md
- Security model: docs/SECURITY_MODEL.md
- Cryptographic design: docs/CRYPTOGRAPHY.md
- Threat model: docs/THREAT_MODEL.md
- LOOM compatibility review: docs/LOOM_COMPATIBILITY.md
- Synchronization protocol: docs/SYNC_PROTOCOL.md
- Data format: docs/DATA_FORMAT.md
- MVP scope and quick start: docs/MVP.md
- Roadmap: docs/ROADMAP.md

## License

Apache-2.0. See LICENSE.
