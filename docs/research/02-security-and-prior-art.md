# Security and prior art

Read 2026-12-25.

## GlobaLeaks
Sources: [threat model](https://docs.globaleaks.org/en/stable/technical/security/threat-model.html),
[encryption protocol](https://docs.globaleaks.org/en/stable/technical/security/encryption-protocol.html).

- A key pair per user and per report, with a symmetric content key (AES-256-GCM).
- Anonymous reporters get a 16-digit receipt code.
- File metadata is not removed automatically, because it may be evidence.
- Default retention is 90 days.
- Stated limits: no protection against malware on a user's device, or against reports whose content identifies the reporter.
- The docs do not say explicitly whether encryption runs in the browser. They do say that the backend generates user and file keys.

## SecureDrop
Built for journalism and strong adversaries. A [protocol for end-to-end encryption](https://dl.acm.org/doi/10.1145/3830454.3832616)
has been published. We have only seen a summary of it.

## Browser encryption has a limit
The server that stores the ciphertext also delivers the code that encrypts it. A compromised server can send modified
code to selected users ([Mozilla on the problem](https://hacks.mozilla.org/2026/05/trustworthy-javascript-for-the-open-web/)).
See [ADR 0004](../adr/0004-encryption.md).

## Threat model

| Threat | Mitigation | Residual risk |
|--------|------------|---------------|
| Stolen database dump | Encrypted content, master key outside the database | Metadata: dates, the sender and kind of each message, the length of each text, and the order of reports within a day |
| Guessed receipt code | 100 bits of randomness, rate limiting | A stolen code shows the dates and messages of the case, but not the report |
| Flooded case | At most 200 messages from the reporter per case, rate limiting | Many cases can still be created over time |
| The accused person is an administrator | Per-case access, conflicts of interest block access | Anyone with operational access |
| Tracing through logs | No IP address or user agent logged for reporters | Network, proxy, employer firewall |
| File metadata reveals the reporter | Warning and optional removal before upload | The content of the file |
| Later tampering | Hash-chained audit log | Anyone able to rewrite the whole chain |
| Compromised server | Hardening, minimal attack surface | Plaintext can be read. Stated limitation |

### Notes
- Encryption does not hide length: the length of a ciphertext reveals the length of the text.
- Only dates are stored, but the way the database stores rows can still reveal the order of reports within a day.
- Someone who can write to the database can delete the last messages of a case without a trace, until there is an audit log
  (ADR 0008). Changed, moved and re-attributed messages are noticed, and so are changed dates and kinds.
- **Before public hosting:** behind an HTTPS proxy, every visitor seems to have the proxy's address and shares one rate
  limit. nginx must then read the real address with `real_ip`, trust only that proxy, and still never log addresses.

## Versions (crates.io, releases.rs, angular.dev, tailwindcss.com)
Rust 1.101.0 · axum 0.8.9 · sqlx 0.9.1 · utoipa 6.0.0 · argon2 0.6.0 · chacha20poly1305 0.11.0 ·
webauthn-rs 0.6.3 · Angular 22.3.4 · Tailwind 4.3

The project builds with these versions, except argon2, which is not used. `Cargo.lock` and
`package-lock.json` hold the exact versions in use.

## Feature examples

**Version 1**
- As a reporter, I can submit a report without giving my name and receive a receipt code.
- As a reporter, I can use the code to see the status, answer follow-up questions and add attachments.
- As a reporter, I can request a physical meeting.
- As a reporter, I can use the site in English or Swedish.
- As a case handler, I see cases sorted by nearest deadline.
- As a case handler, I can acknowledge receipt using a template.
- As a case handler, I can close a case, and the deletion date is set automatically.

**Later**
- Conflict of interest: a case handler named in a report cannot see the case.
- Oral report records that the reporter can check and sign.
- Two-person approval before an identity is revealed.
- Statistics without personal data.
- More languages and multiple organizations.

**Not planned:** Tor, end-to-end encryption in the browser, AI classification, mobile app.
