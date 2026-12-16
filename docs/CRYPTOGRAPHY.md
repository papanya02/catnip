# Cryptographic design and implementation status

**Status: an experimental local-vault implementation exists; this is not an audit or production approval.**

## Implemented in format v1

- Password KDF: Argon2id v1.3, 64 MiB memory, 3 iterations, 1 lane.
- KDF salt: 16 bytes from the operating-system CSPRNG, regenerated on every save.
- Authenticated encryption: XChaCha20-Poly1305.
- Nonce: 24 random bytes from the operating-system CSPRNG, regenerated on every save.
- Fixed associated data: `CATNIP-VAULT\\0v1`.
- Strictly validated envelope format/version, cipher identifier and KDF parameters.
- Bounded input: maximum 16 MiB serialized plaintext and 24 MiB encoded envelope.
- Derived key and decrypted plaintext buffers use `zeroize` wrappers.

The v1 implementation derives the encryption key directly from the master password and salt. It does **not** yet generate a separate random VMK or wrap that VMK with a KEK. The KEK/VMK hierarchy described in the target architecture is a future format revision and requires an explicit migration plan.

## Required next format revision

1. Generate a unique random KDF salt.
2. Derive a KEK from the master password using versioned Argon2id parameters.
3. Generate a random VMK using the OS CSPRNG.
4. Wrap the VMK using AEAD and bind the vault format version, KDF identifier and parameters as associated data.
5. Derive or generate domain-separated data keys from the VMK.
6. Persist only the versioned header and encrypted payloads.

## Unlock

1. Parse and validate the bounded versioned header.
2. Reject unknown mandatory algorithms, parameters and unsupported format versions.
3. Derive the key using the parameters accepted by the format version.
4. Authenticate and decrypt the payload.
5. Treat any authentication failure as an unlock failure.
6. Keep decrypted material only for the lifetime of the unlocked session, with best-effort zeroization on lock.

## Object and file encryption

The current MVP encrypts one serialized vault payload. It does not yet provide per-object encryption or encrypted attachments. Large files require bounded-memory chunked AEAD with authenticated chunk indexes, total size and finalization metadata. A partially authenticated file must never be exposed as a successful plaintext export.

## Limitations

The current format uses a fixed AAD value and fixed KDF parameters validated before decryption. A future format must authenticate all security-relevant header metadata. Zeroization cannot guarantee removal of every copy made by compilers, allocators, runtimes, operating systems, swap, crash dumps or malicious processes.

## No custom cryptography

CATNIP composes established libraries and documented algorithms. It does not invent ciphers, KDFs, key exchanges or protocol handshakes. Independent review, dependency auditing, fuzzing and migration tests are required before production use.
