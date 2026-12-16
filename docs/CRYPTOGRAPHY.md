# Cryptographic design and implementation status

**Status: an experimental local-vault implementation exists; this is not an audit or production approval.**

## Implemented vault envelope v2

- Password KDF: Argon2id v1.3, 64 MiB memory, 3 iterations, 1 lane.
- KDF salt: 16 random bytes from the operating-system CSPRNG, regenerated on each password wrap.
- A random 32-byte VMK is generated independently for each newly encrypted vault.
- The password-derived KEK wraps the VMK with XChaCha20-Poly1305 and a dedicated key-wrapping AAD domain.
- Vault payload data is encrypted with the VMK and a separate random 24-byte nonce.
- Vault payload and VMK wrapping use distinct AAD domains.
- The envelope validates fixed KDF and cipher parameters and bounds serialized plaintext to 16 MiB.
- Derived keys, the VMK and decrypted payload buffers use `zeroize` wrappers.

The v2 hierarchy separates the user's password from the data-encryption key. It is the foundation for future password rewrapping and device-key access, but those workflows are not yet implemented.

## Backward compatibility and migration

The reader accepts both v1 and v2 envelopes. V1 vaults continue to decrypt using the original password-derived data key and v1 AAD. Any subsequent vault save writes v2, so the existing atomic persistence path performs an implicit v1-to-v2 migration after the user successfully unlocks and changes the vault. The original v1 file should be backed up before first opening with a newer CATNIP build.

## Unlock

1. Parse and validate the bounded versioned header.
2. Reject unknown mandatory algorithms, parameters and unsupported format versions.
3. Derive the KEK from the password and the versioned KDF parameters.
4. For v2, authenticate and unwrap the VMK, then authenticate and decrypt the payload. For v1, use the legacy direct-key path.
5. Treat any authentication failure as an unlock failure.
6. Keep decrypted material and keys only for the lifetime of the unlocked session, with best-effort zeroization on lock.

## File encryption container v1

The file-transfer path uses a separate portable .catnip container and does not alter the vault envelope format.

- Passphrase KDF: the same Argon2id v1.3 profile (64 MiB, 3 iterations, 1 lane), with a fresh 16-byte random salt per file.
- Cipher: XChaCha20-Poly1305.
- Chunk size: 64 KiB, streamed with bounded memory.
- Nonce: a fresh 16-byte random per-file prefix concatenated with a monotonically increasing 64-bit chunk counter.
- Associated data: a file-format domain separator, chunk counter and final-chunk flag.
- Finalization: an authenticated empty final record is mandatory; missing, reordered, truncated, modified or trailing data is rejected.
- The original filename is not embedded in the container. File size and approximate chunk count remain observable.
- CLI and Desktop write to a temporary file and publish the destination only after successful final authentication. Existing destination files are not overwritten.

For transfer, encrypt on the sender device, send the .catnip container over any transport, and communicate the passphrase through a separate channel. This protects file contents from the transport provider, but it is passphrase-based sharing rather than device identity-based access control. Use a long, unique passphrase. A recipient public-key mode and paired-device transfer are future work.

The stream API can write authenticated chunks before it knows whether the final marker is valid; callers must stage decrypted output in a temporary destination and expose it only after the function returns success. The shipped CLI and Desktop workflows follow this rule.

## Limitations

The current format uses a fixed AAD value and fixed KDF parameters validated before decryption. A future format must authenticate all security-relevant header metadata. Zeroization cannot guarantee removal of every copy made by compilers, allocators, runtimes, operating systems, swap, crash dumps or malicious processes.

## No custom cryptography

CATNIP composes established libraries and documented algorithms. It does not invent ciphers, KDFs, key exchanges or protocol handshakes. Independent review, dependency auditing, fuzzing and migration tests are required before production use.
