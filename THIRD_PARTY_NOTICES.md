# Third-party notices

No third-party source code has been copied into CATNIP at this stage.

## Planned dependencies

The following are candidates, not yet selected or vendored dependencies. Versions, maintenance, advisories and licenses must be checked when the Rust workspace is introduced.

- RustCrypto Argon2 implementation
- RustCrypto ChaCha20-Poly1305 / XChaCha20-Poly1305 implementation
- HKDF and SHA-2 implementations
- `zeroize` and `secrecy`
- `sqlx`
- `clap`
- Tauri 2

## LOOM

The LOOM/NEXUS repository is separately licensed under Apache-2.0. CATNIP currently references it as an external project and has not copied its source code. Any future dependency or code reuse must retain applicable notices and be reviewed against the exact upstream version.
