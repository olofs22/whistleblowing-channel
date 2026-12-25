# 0006 Passkeys for case handlers

Status: Accepted · 2026-12-25

## Context
Case handler accounts give access to sensitive cases.

## Decision
WebAuthn through `webauthn-rs`. Server-side sessions in the database, with an `HttpOnly`, `Secure`, `SameSite=Strict` cookie.
Authorization is checked per case in the application layer. The administrator role gives no access to case content.

## Alternatives
- Password (Argon2id) and TOTP: simpler to demo, but open to phishing.
- OIDC with an external provider: a good later addition.
- JWT in browser storage: hard to revoke and exposed to XSS.

## Consequences
We need a procedure for lost devices. The demo needs a separate developer login that is excluded from release builds.
