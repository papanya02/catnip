# Synchronization Protocol

**Status: proposed; no sync API is implemented.**

## Invariants

- Clients encrypt objects before upload.
- The server never decrypts vault payloads or receives vault keys.
- Each object has a stable opaque ID, format version and revision identifier.
- Every mutation is authenticated and authorized for a device.
- Upload operations are idempotent.
- Deletions are represented by encrypted or minimally revealing tombstones.
- Concurrent revisions are preserved; last-write-wins is not an acceptable conflict policy.

## Initial HTTPS API proposal

- `GET /health`
- `GET /api/v1/sync/changes?cursor=...`
- `POST /api/v1/sync/push`
- `POST /api/v1/devices/register`
- `GET /api/v1/devices`
- `POST /api/v1/devices/{id}/revoke`

All production endpoints require HTTPS, strict request limits, authenticated device authorization and bounded database operations. Administrative controls must not be publicly exposed.

## Conflict semantics

If different objects change, both changes are accepted. If the same object has concurrent parent revisions, the server retains both immutable revisions and returns a conflict. Resolution creates a new revision whose ancestry references the conflicting revisions. The server must not inspect plaintext to merge fields.

## LOOM transport

LOOM is an optional future transport/session adapter, not the sync data model. The same encrypted object envelope must work over HTTPS and any future authenticated peer transport. LOOM session keys do not encrypt or unwrap vault data keys.
