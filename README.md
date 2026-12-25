# Whistleblowing channel (portfolio project)

Rust (Axum, SQLx, PostgreSQL) and Angular with Tailwind. The interface is planned in English and Swedish.

> Demonstration project. It has had no legal or security review. Do not enter real data.
> Encryption is planned on the server, so anyone who takes over the running server could read reports.

## Documentation
- [Legal requirements](docs/research/01-legal-requirements.md)
- [Security, prior art and features](docs/research/02-security-and-prior-art.md)
- [Architecture decision records](docs/adr/)
- Guidelines: [architecture](docs/guidelines/architecture.md), [code](docs/guidelines/code.md),
  [design](docs/guidelines/design.md), [translation](docs/guidelines/translation.md)

## Milestones
1. Foundation: workspace, Angular with English and Swedish builds, Docker Compose, CI.
2. Submit a report and receive a receipt code, with encryption.
3. Follow-up with the code, and messages.
4. Case handler view, deadlines, passkeys.
5. Audit log, retention, DPIA template, accessibility review.

## Contributing
- Follow the [Git rules](docs/guidelines/code.md#git) and the [pull request template](docs/pull_request_template.md).
- Never include "Generated with Claude" or similar text in commits, pull requests or files, and never add Claude as a co-author.
