# LOOM Compatibility and Security Review

**Review basis:** public `papanya02/loom-protocol` default branch, inspected 2026-12-16. The reviewed source identifies itself as NEXUS 0.2 / an experimental identity-aware P2P runtime. This is a source review, not an independent audit.

## Repository and license

- Repository: https://github.com/papanya02/loom-protocol
- Default branch: `main`
- Current package: `nexus` 0.2.0
- Rust edition: 2024; declared minimum Rust 1.85
- License: Apache-2.0
- Structure: one Cargo package with modules in `src/`; no reusable library crate/API is currently published.

Apache-2.0 is compatible with CATNIP's Apache-2.0 licensing in principle. CATNIP has not copied LOOM source code. Any future reuse must preserve license and copyright notices and re-check the exact dependency graph.

## Inspected implementation

Files reviewed:
- `Cargo.toml`
- `src/identity.rs`
- `src/crypto.rs`
- `src/capability.rs`
- `src/path.rs`
- `src/transport.rs`
- `src/wire.rs`
- `src/node.rs`
- `docs/ARCHITECTURE.md`
- `docs/IDENTITY.md`
- `docs/RFC-0002.md`
- `docs/THREAT_MODEL.md`
- `docs/ROADMAP.md`
- `README.md`
- `LICENSE`

## Reusable concepts

1. Noise XX through the maintained `snow` crate, with pattern `Noise_XX_25519_ChaChaPoly_BLAKE2s`.
2. Stable Ed25519 root identity separated from a Noise X25519 static key.
3. Root-signed certificate binding the root identity to the Noise static key.
4. Post-handshake verification that the certified Noise key equals the remote static key authenticated by Noise.
5. Stable Peer ID derived from the root public key and explicit peer pinning.
6. Typed capability identifiers and versions.
7. A transport adapter boundary and bounded length-prefixed records.

These are useful starting points, not proof of protocol security.

## Gaps and risks

| Area | Observed state | CATNIP decision |
|---|---|---|
| Library API | Single binary package; no `lib.rs` | Do not depend on it as a stable library yet |
| Private-key storage | Root and Noise private keys stored in plaintext JSON | Never use this storage for CATNIP device keys |
| Identity lifecycle | No complete rotation, expiry, recovery or revocation workflow | CATNIP device authorization remains separate |
| Sessions | One request/response workflow; no session pool or reconnect continuity | Adapter must expose bounded lifecycle and cancellation |
| Replay protection | Fixed message IDs in the example profile; no complete replay/idempotency model | CATNIP sync protocol must define its own replay/idempotency semantics |
| Wire format | JSON envelope | Require versioned schema and strict limits; consider canonical binary encoding later |
| Transport | TCP only | Do not claim QUIC, relay, NAT traversal or anonymity |
| Capability negotiation | Exact version intersection | Define downgrade and mandatory-capability policy before use |
| DoS controls | Bounded record size and handshake timeout; limited concurrency controls | Add per-peer quotas, bounded concurrent handshakes and rate limits |
| Audit | No independent audit | Explicitly experimental |

## Integration decision

CATNIP will not make LOOM a dependency of the first local vault release.

A dedicated `catnip-loom` adapter is planned, but initially gated behind an opt-in Cargo feature and unavailable in production builds until the upstream project exposes a reviewed reusable library API and passes the integration security gate.

The primary initial sync transport should be HTTPS to the CATNIP Axum server:
- TLS with certificate validation protects the network hop.
- CATNIP AEAD protects vault objects independently.
- Device authorization is checked by CATNIP.
- The server stores ciphertext only.

LOOM may later provide authenticated peer-to-peer sessions or an alternate transport. It must not replace vault encryption and must not be used to derive vault keys.

## Identity and key separation

The following key domains must remain independent:
- LOOM Ed25519 root signing key.
- LOOM Noise X25519/session key material.
- CATNIP device authorization/signing keys.
- CATNIP vault master key.
- CATNIP data-encryption keys.
- CATNIP recovery material.

Never reuse an Ed25519 signing key as an encryption key. Never derive a VMK from a Peer ID. Never send the master password or VMK to LOOM. A pairing exchange may transfer only a VMK or other required key material wrapped for the verified recipient device, with explicit user approval and transcript/identity binding.

## Required upstream work before production integration

1. Extract a documented reusable library API without forcing CATNIP to depend on CLI internals.
2. Replace plaintext key persistence with an OS-keystore or separately encrypted identity store.
3. Specify session lifecycle, close semantics, cancellation and timeouts.
4. Specify replay protection, request IDs, idempotency and sequence handling.
5. Add bounded concurrency, per-peer quotas and rate limiting.
6. Define capability downgrade policy and protocol version negotiation.
7. Add fuzzing, property tests, negative identity-binding tests and interoperability vectors.
8. Define key rotation, revocation and expiry.
9. Obtain independent protocol and implementation review.

## Security limitations

Noise does not imply anonymity. IP addresses, traffic timing, traffic volume and peer relationships may remain observable. Revocation cannot erase data already copied by a previously authorized peer. Neither LOOM nor CATNIP is independently audited as of this review.

## Conclusion

LOOM has promising modular concepts and useful identity-binding code, but the current repository explicitly describes itself as experimental. Keep the integration optional and isolated. CATNIP's at-rest encryption and HTTPS ciphertext synchronization must remain secure even if LOOM is absent, unavailable or later replaced.
