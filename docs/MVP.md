# CATNIP local vault MVP

This branch introduces the first executable vertical slice: a local encrypted vault and CLI.

## Included

- Argon2id key derivation (64 MiB, 3 iterations, 1 lane).
- XChaCha20-Poly1305 authenticated encryption with a fresh 128-bit salt and 192-bit nonce on every save.
- Versioned JSON envelope with strict algorithm/parameter validation.
- CLI commands: `init`, `put`, `get`, `list`, `delete`.
- Hidden password/value prompts; values are not accepted as command-line arguments.
- Atomic temp-file replacement and a CI workflow for format, Clippy, and tests.

## Quick start

```sh
cargo build --release
cargo run --release -- init
cargo run --release -- put email
cargo run --release -- get email
cargo run --release -- list
cargo run --release -- delete email
```

Use `--vault /absolute/path/to/file` before the subcommand to select another vault file.

## Scope and limitations

This is a local single-user MVP, not yet the complete product described in the architecture. It does not yet include attachments, desktop UI, remote sync, device management, server, recovery, or LOOM transport. Do not treat it as independently audited security software. Back up the encrypted vault file; loss of the master password means loss of access.

The file is encrypted at rest. The CLI process necessarily handles decrypted values in memory and prints requested values to stdout. Avoid shell logging, terminal recording, and untrusted machines.
