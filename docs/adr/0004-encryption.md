# 0004 Server-side encryption with one key per case

Status: Accepted · 2026-12-25

## Context
Reports contain highly sensitive information. End-to-end encryption in the browser is weakened by the fact that
the server delivers the code (see [research 02](../research/02-security-and-prior-art.md)).

## Decision
Envelope encryption:
- Each case gets a random data key (XChaCha20-Poly1305).
- The data key is stored encrypted with a master key that is kept outside the database.
- Each field is encrypted with a fresh nonce. The case ID and field name are bound as associated data.
- The retention job deletes both the case key and the case data.

## Alternatives
- End-to-end encryption in the browser: stronger against passive server access, but makes key management and recovery hard.
- Disk encryption only: does not protect against a database dump.

## Consequences
Anyone who takes over the running server can read plaintext. The README must state this openly.
Deleting a key is not enough while old backups of the key table exist, so backups need their own retention limit.
We use established cryptography libraries and never design our own algorithms.
