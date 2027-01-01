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

The staff endpoints support enrollment, sign-in, session checks, logout, assigned cases, report details
and replies. Case IDs travel in request bodies. The session lookup, account status and assignment come from one database
snapshot. The application checks the role, account and case before opening the encrypted report.
An expired session, a missing assignment and an unknown case all give the same empty result.

The case list returns readable and damaged cases separately, so that one damaged case does not hide the others.
A case with a changed or impossible date, a changed or missing message, or no case key is listed by its ID only, without
dates, and logged.

The dashboard hides its content when the access check fails. It keeps the open case and an unsent reply until the
next successful check. An ended session or a removed assignment clears them. If a case cannot be reloaded, the page
says that it may be out of date.

Failures in the case store, the database and sign-in are logged with their cause. The client still gets a generic 503.
Log output from `webauthn-rs-core` is always suppressed, because it can contain parts of a request.

Disabling an account or changing its role clears its sessions and assignments. Re-enabling the account
does not restore them. Removing one assignment takes effect on the next read. An already authorized
read can still finish. Replies lock the case and hold the session, account and assignment until the
write commits. Disabling an account or changing its role also deletes its passkey and invitation.
Deleting a passkey revokes its sessions.

The demo uses one passkey per handler. The invitation expires after ten minutes. The browser receives
a random challenge cookie. The matching WebAuthn state lives in one API process for up to five minutes.
Restarting the process interrupts pending ceremonies. A multi-instance deployment would need shared
state or request affinity. At most 1,024 ceremonies can be pending, and at most five per account.
A new one replaces that account's oldest. Someone who knows an account ID can therefore still push out
a pending sign-in of that account. IDs are random and nginx limits the request rate. Completion consumes
the state and rechecks the account and invitation or credential revision before writing the session.

The browser receives an opaque one-hour session cookie. The database holds digests of the random
invitation and session tokens. The API checks the configured origin on every staff request.
The local provisioning command requires database access. A separate developer login, an audit log
and a supervised recovery interface remain to be built.

## Planned lost device procedure

1. Disable the affected account. Arrange coverage for its open cases without disclosing reports to the administrator.
2. Revoke the lost credential and any pending sign-in or enrollment challenges. Keep the account disabled
   until an authorized person has verified the handler's identity through an independent channel.
3. Enroll a replacement passkey through the supervised enrollment flow. Verify that the former credential
   and sessions no longer work before granting access to cases again.
4. Restore only approved assignments. Record the recovery and assignment changes without including report text.
