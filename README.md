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

## Run it locally
Requires Docker with Compose.

1. Copy `.env.example` to `.env`.
2. Set `POSTGRES_PASSWORD` in `.env`. Use letters and digits only, because the password is part of a URL.
3. Run `docker compose up --build`.
4. Open http://localhost:8080.

The site can only be reached from your own computer. http://localhost:8080/api/health/ready shows whether the API can
reach the database.

Stop with `docker compose down`. The database keeps the password it was first started with. To change it, run
`docker compose down --volumes`, which also deletes all data, and start again.

## Milestones
1. Foundation: workspace, Angular with English and Swedish builds, Docker Compose, CI.
2. Submit a report and receive a receipt code, with encryption.
3. Follow-up with the code, and messages.
4. Case handler view, deadlines, passkeys.
5. Audit log, retention, DPIA template, accessibility review.

## Contributing
- Follow the [Git rules](docs/guidelines/code.md#git) and the [pull request template](docs/pull_request_template.md).
- Never include "Generated with Claude" or similar text in commits, pull requests or files, and never add Claude as a co-author.
