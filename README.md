# CATNIP

**Everything private. Everywhere.**

CATNIP is a local-first encrypted vault. This repository currently contains an early, single-user local MVP: a Rust encryption core, terminal client and Tauri 2 desktop client.

> **Security status: experimental.** The local encrypted-vault flow is implemented and CI-tested, but CATNIP has not received an independent security audit. Do not use it as the sole copy of irreplaceable credentials.

## Implemented

- Create, unlock and lock a local encrypted vault.
- Add/replace, retrieve, list and delete named secrets.
- Generate strong random passwords with the operating-system CSPRNG (12–128 characters, guaranteed character-class coverage) from the CLI or desktop app.
- Encrypt and decrypt arbitrary files through the Rust Core, CLI and desktop app using a portable `.catnip` container.
- Stream file encryption in authenticated 64 KiB XChaCha20-Poly1305 chunks; plaintext is not published unless the complete encrypted stream authenticates.
- Argon2id key derivation (64 MiB, 3 iterations, 1 lane) wrapping a random 256-bit vault master key (VMK) in envelope v2.
- Backward-compatible reads of v1 vaults; subsequent saves migrate them to the VMK-wrapped v2 envelope.
- Native file and destination pickers in the desktop secure-transfer workflow.
- XChaCha20-Poly1305 authenticated encryption with fresh random salt and nonce for each save.
- Versioned JSON envelope with strict algorithm and KDF parameter validation.
- Hidden terminal prompts for master passwords and secret values.
- Zeroizing wrappers for in-memory entry values and decrypted plaintext buffers. Secret-bearing model types intentionally do not implement `Debug`.
- Atomic temporary-file replacement; restrictive 0700/0600 permissions on Unix.
- Tauri 2 + React desktop UI for create/unlock, list, add, reveal, delete and lock.
- GitHub Actions checks for Rust formatting, Clippy, tests, and frontend production build.

## CLI quick start

Requires Rust stable.

```sh
cargo run -p catnip --release -- init
cargo run -p catnip --release -- put email
cargo run -p catnip --release -- get email
cargo run -p catnip --release -- list
cargo run -p catnip --release -- delete email
cargo run -p catnip --release -- generate --length 32
cargo run -p catnip --release -- change-password
cargo run -p catnip --release -- encrypt ./report.pdf ./report.pdf.catnip
cargo run -p catnip --release -- decrypt ./report.pdf.catnip ./report-restored.pdf
```

File encryption and decryption prompt for a hidden passphrase of at least 12 bytes. Send the encrypted `.catnip` file over any channel, but deliver the passphrase through a different channel. The desktop app offers the same workflow with source and destination paths. Existing output files are never overwritten. The default vault location uses the operating system's per-user local data directory. Pass `--vault /absolute/path/to/file` before the subcommand to choose a different file. Secret values are prompted interactively and are not placed in shell history. The `get` and `generate` commands intentionally print their output to stdout; avoid shell logging or piping secrets into untrusted commands.

## Desktop quick start

Requires Node.js 22+, Rust stable and the [Tauri 2 platform prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
cd apps/desktop
npm install
npm run tauri dev
```

The desktop client defaults to the platform's local application data directory and also accepts a custom vault path. The unlocked workspace includes native file pickers for encryption/decryption, encrypted vault backup, and master-password rotation. To restore a backup, choose the backup file in the vault path field and unlock it with the master password.

## Workspace

- `crates/catnip-core` — encrypted envelope, KDF, AEAD and vault data model.
- `crates/catnip-cli` — terminal application.
- `apps/desktop` — Tauri 2 + React desktop client.
- `docs/` — architecture, cryptographic design, threat model, format, sync and LOOM review.

## Security boundary and limitations

This is a local single-user MVP, not the complete product described in the architecture. It does **not** yet include automatic device-to-device pairing, a sync server, an Axum/SQLite server, offline queue, conflict resolution, device pairing/revocation, recovery, or LOOM transport.

The desktop UI necessarily receives a revealed secret as a JavaScript string when the user asks to reveal it. The CLI's `get` command prints secrets to stdout. Zeroization is best effort and cannot erase every copy made by an allocator, runtime, operating system, swap, crash dump or compromised endpoint.

Back up the encrypted vault file. The master password cannot be recovered if lost. Do not treat this experimental MVP as a production-grade password manager.

## Design documents

- Architecture: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Security model: [docs/SECURITY_MODEL.md](docs/SECURITY_MODEL.md)
- Cryptographic design and implementation status: [docs/CRYPTOGRAPHY.md](docs/CRYPTOGRAPHY.md)
- Threat model: [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md)
- LOOM compatibility review: [docs/LOOM_COMPATIBILITY.md](docs/LOOM_COMPATIBILITY.md)
- Synchronization protocol: [docs/SYNC_PROTOCOL.md](docs/SYNC_PROTOCOL.md)
- Data format: [docs/DATA_FORMAT.md](docs/DATA_FORMAT.md)
- MVP scope: [docs/MVP.md](docs/MVP.md)
- Roadmap: [docs/ROADMAP.md](docs/ROADMAP.md)

## License

Apache-2.0. See [LICENSE](LICENSE).
