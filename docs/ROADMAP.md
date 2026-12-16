# Roadmap

This roadmap distinguishes shipped code in the current MVP branch from planned architecture. A checked box means code exists; it does not imply an independent security audit.

## Current MVP — implemented slice

- [x] Rust workspace with core, CLI and Tauri desktop backend.
- [x] Versioned encrypted vault envelope.
- [x] Argon2id key derivation and XChaCha20-Poly1305 authenticated encryption.
- [x] Fresh random salt and nonce for each save.
- [x] Zeroizing wrappers for derived keys, serialized plaintext buffers, master-password buffers and entry values.
- [x] Local atomic file persistence with restrictive Unix permissions.
- [x] CLI: init, put, get, list and delete.
- [x] Desktop: create/unlock, list, add, reveal, delete and lock.
- [x] Crypto unit tests and CI for Rust lint/tests and frontend build.
- [x] Chunked authenticated file encryption/decryption in Core, CLI and Desktop.
- [x] Portable passphrase-protected `.catnip` file container with authenticated finalization marker.

The current MVP derives an encryption key directly from the master password. A separate random vault master key (VMK), wrapped by a KEK, is a future format revision and is not implemented yet.

## Stage 0 — Repository and security foundation
- [x] Inspect existing CATNIP repository and license.
- [x] Inspect LOOM/NEXUS source, docs and license.
- [x] Document LOOM compatibility and integration security gate.
- [x] Establish architecture, security and threat-model documents.
- [x] Add Rust workspace and CI.
- [ ] Verify all dependency versions, advisories and licenses.

## Stage 1 — Local vault hardening
- [x] Versioned model and encrypted data format.
- [x] Argon2id derivation and XChaCha20-Poly1305 encryption.
- [x] Local encrypted persistence.
- [x] Vault create, unlock, lock and basic CRUD.
- [x] Core crypto unit tests.
- [x] Random VMK generation and KEK-based VMK wrapping (vault envelope v2).
- [x] Backward-compatible v1 reader; successful subsequent writes migrate to v2.
- [ ] Explicit schema migrations and recovery from interrupted writes.
- [x] Negative and backward-compatibility tests for v1/v2 envelopes.
- [ ] Property-based and integration tests.
- [x] Encrypted vault backup from the Desktop app (ciphertext copy).
- [ ] Restore verification workflow and CLI backup/restore integration.

## Stage 2 — CLI
- [x] Hidden password and secret input.
- [x] Vault initialization.
- [x] Add/replace, get, list and delete entries.
- [ ] Separate interactive unlock/lock session and status.
- [ ] Search and organization.
- [x] Cryptographically secure password generator in Core, CLI and Desktop.
- [x] Desktop encrypted backup and master-password rotation.
- [ ] CLI backup/restore integration and automated backup verification.
- [ ] CLI integration tests.
- [x] `encrypt` and `decrypt` commands with hidden passphrase prompts and atomic no-clobber output.

## Stage 3 — Desktop
- [x] Tauri 2 + React + TypeScript.
- [x] Create/unlock vault and core item workflows.
- [x] One-click secure password generation.
- [x] Lock command and in-memory session state.
- [ ] Clipboard best-effort protections and configurable auto-lock.
- [ ] Keyboard accessibility and UI workflow tests.
- [x] Native file and destination pickers for encrypted file transfer.
- [x] Native encrypted vault backup and master-password rotation controls.
- [ ] Settings and restore verification workflow.
- [x] Desktop secure file encrypt/decrypt workflow (path-based in this increment).
- [ ] Windows/macOS build and packaging verification.

## Stage 4 — Sync and server
- [ ] Versioned sync protocol and opaque ciphertext API.
- [ ] Axum + SQLite server, limits and authorization.
- [ ] Offline queue, idempotency and retry.
- [ ] Conflict preservation and resolution.
- [ ] Two-client integration tests.

## Stage 5 — Devices, files and recovery
- [ ] Secure device pairing and revocation.
- [ ] Recipient public-key encryption and QR-based one-time transfer invitations.
- [ ] Encrypted recovery material.
- [x] Chunked authenticated file format.
- [ ] File metadata privacy, directory/archive workflow and cross-platform large-file integration tests.
- [ ] Backup/restore and corruption tests.

## Stage 6 — LOOM adapter
- [ ] Upstream reusable library API and key-storage improvements.
- [ ] `catnip-loom` behind explicit feature gate.
- [ ] Identity binding, session lifecycle and bounded messages.
- [ ] Replay, revocation, cancellation and malformed-frame tests.
- [ ] Independent security review before production enablement.

## Stage 7 — Release
- [ ] Cross-platform CI and packaging.
- [ ] Dependency/license audit.
- [ ] Fuzzing and security review.
- [ ] Reproducible release artifacts and documented recovery process.
