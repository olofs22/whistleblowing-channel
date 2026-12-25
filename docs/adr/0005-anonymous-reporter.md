# 0005 Reporters get a receipt code, not an account

Status: Accepted · 2026-12-25

## Context
An account or email address links the report to a person.

## Decision
- The code is 20 characters of Crockford Base32 (100 bits) from a cryptographic random generator, shown once.
- The database stores only an HMAC-SHA-256 of the code, using a secret kept outside the database. The code has enough
  entropy that a slow hash is unnecessary, and a deterministic value allows lookup.
- The code is sent in the POST body, never in the URL.
- No IP address or user agent is stored. Rate limiting state is kept in memory only.

## Alternatives
- 16 digits, as in GlobaLeaks (about 53 bits): easier to type, but weaker.
- Email account: convenient, but reveals the reporter's identity.

## Consequences
A lost code cannot be recovered. The interface must say so clearly.
