# Roadmap

This roadmap describes intended work, not completed features.

## Stage 0 — Repository and security foundation
- [x] Inspect existing CATNIP repository and license.
- [x] Inspect LOOM/NEXUS source, docs and license.
- [x] Document LOOM compatibility and integration security gate.
- [x] Establish architecture, security and threat-model documents.
- [ ] Add Rust workspace and CI after a Rust toolchain is available.
- [ ] Verify current dependency versions, advisories and licenses.

## Stage 1 — Local vault
- [ ] Versioned model and encrypted data format.
- [ ] Argon2id KEK derivation and random VMK wrapping.
- [ ] XChaCha20-Poly1305 object encryption with authenticated metadata.
- [ ] Local encrypted persistence and migrations.
- [ ] Vault create, unlock, lock and CRUD.
- [ ] Unit, negative and integration tests.

## Stage 2 — CLI
- [ ] Secure password input.
- [ ] Init/unlock/lock/status.
- [ ] CRUD, search, organization and password generator.
- [ ] Encrypted backup and restore.
- [ ] CLI integration tests.

## Stage 3 — Desktop
- [ ] Tauri 2 + React + TypeScript.
- [ ] Onboarding, vault unlock and core item workflows.
- [ ] Clipboard best-effort protections and auto-lock.
- [ ] Keyboard accessibility and UI workflow tests.

## Stage 4 — Sync and server
- [ ] Versioned sync protocol and opaque ciphertext API.
- [ ] Axum + SQLite server, limits and authorization.
- [ ] Offline queue, idempotency and retry.
- [ ] Conflict preservation and resolution.
- [ ] Two-client integration tests.

## Stage 5 — Devices, files and recovery
- [ ] Secure device pairing and revocation.
- [ ] Encrypted recovery material.
- [ ] Chunked authenticated file format.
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
