# CATNIP Architecture

**Status: proposed architecture. No executable components are implemented yet.**

## System boundaries

```text
Desktop (Tauri/React)       CLI (Rust)
          |                    |
          +------ catnip-core--+
                     |
        +------------+------------+
        |            |            |
   catnip-crypto  catnip-model  catnip-storage
        |            |            |
        +-------- encrypted vault+
                     |
                 catnip-sync
                     |
             HTTPS / Axum server
                     |
              opaque ciphertext

Optional communication subsystem:
catnip-loom -> LOOM identity/session API (only after security gate)
```

## Trust boundaries

1. **Vault crypto** is the authority for encryption of persisted and synchronized vault content.
2. **Identity** maps an authorized local device to a vault. Device authorization is separate from network connectivity.
3. **Sync** transports versioned encrypted objects and detects conflicts. It does not decrypt vault content.
4. **Server** stores ciphertext, opaque object identifiers and limited operational metadata.
5. **LOOM adapter** may authenticate peer communication. It must never own vault encryption keys or replace CATNIP's encrypted object format.

## Key separation

The master password is an input to a password KDF and is never persisted or transmitted. A random vault master key is wrapped by a password-derived key-encryption key. Domain-separated subkeys protect distinct object classes. Device signing keys, transport/session keys, vault keys and recovery material are independent.

No Ed25519 signing key is reused as an encryption key. No vault key is derived from a LOOM Peer ID.

## Local-first operation

Creating, unlocking, reading, editing, searching and backing up a local vault must not require a server. Synchronization is an optional transport of already-encrypted, versioned objects.

## Initial implementation order

1. Versioned model and cryptographic format.
2. Local encrypted vault lifecycle and tests.
3. CLI over the shared core.
4. Desktop client over the same core.
5. Sync protocol and conflict model.
6. Server and device authorization.
7. Attachments, recovery and optional LOOM integration.

## Resource constraints

The intended self-hosted server target is a small Linux machine with roughly 5.7 GiB usable RAM and a 256 GB SSD. The initial server should use one process and SQLite, without Redis, Kubernetes or a separate message broker.
