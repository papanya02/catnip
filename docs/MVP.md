# CATNIP local MVP

This document describes what is implemented in the current branch. A checked item is not a claim of independent security audit.

## Included

- Argon2id key derivation (64 MiB, 3 iterations, 1 lane).
- XChaCha20-Poly1305 authenticated encryption with a fresh 128-bit salt and 192-bit nonce on every save.
- Versioned JSON envelope with strict algorithm and KDF parameter validation.
- A 16 MiB plaintext limit and bounded encrypted-envelope parsing.
- CLI commands: `init`, `put`, `get`, `list`, `delete`.
- Tauri 2 desktop app: create/unlock, list, add, reveal, delete and lock.
- Zeroizing wrappers for secret values, derived keys, and decrypted plaintext buffers.
- Atomic temp-file replacement and restrictive Unix directory/file permissions.
- CI for Rust formatting, Clippy, unit tests and frontend production build.

## CLI

Requires Rust stable.

```sh
cargo run -p catnip --release -- init
cargo run -p catnip --release -- put email
cargo run -p catnip --release -- get email
cargo run -p catnip --release -- list
cargo run -p catnip --release -- delete email
```

Use `--vault /absolute/path/to/file` before the subcommand to select another vault file.

## Desktop app

Requires Node.js 22+, Rust stable and the Tauri 2 platform prerequisites.

```sh
cd apps/desktop
npm install
npm run tauri dev
```

The desktop app defaults to the platform local application data directory and also accepts a custom vault path.

## Not included yet

This is a local single-user MVP, not the complete product architecture. It does not yet include a random VMK wrapped by a password-derived KEK, encrypted attachments, remote sync, server, offline queue, conflict resolution, device management, recovery, or LOOM transport. Clipboard protection, auto-lock, cross-platform packaging and an independent security review are also outstanding.

The file is encrypted at rest. The CLI process handles decrypted values in memory and prints requested values to stdout. The desktop UI receives a revealed secret as a JavaScript string when requested. Avoid shell logging, terminal recording and untrusted machines. Back up the encrypted vault file; loss of the master password means loss of access.
