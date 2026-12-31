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

## Implementation status

The first milestone 4 change adds the database tables and an internal read operation. No HTTP endpoint
accepts a staff session yet. The session lookup, account status and assignment come from one database
snapshot. The application checks the role, account and case before opening the encrypted report.
An expired session, a missing assignment and an unknown case all give the same empty result.

Disabling an account or changing its role clears its sessions and assignments. Re-enabling the account
does not restore them. Removing one assignment takes effect on the next read. An already authorized
read can still finish. Session issuance, passkeys, staff provisioning and the audit log remain to be built.

## Lost device procedure for the planned sign-in flow

1. Disable the affected account. Arrange coverage for its open cases without disclosing reports to the administrator.
2. Revoke the lost credential and any pending sign-in or enrollment challenges. Keep the account disabled
   until an authorized person has verified the handler's identity through an independent channel.
3. Enroll a replacement passkey through the supervised enrollment flow. Verify that the former credential
   and sessions no longer work before granting access to cases again.
4. Restore only approved assignments. Record the recovery and assignment changes without including report text.
