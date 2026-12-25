# Whistleblowing channel (portfolio project)

Rust (Axum, SQLx, PostgreSQL) and Angular with Tailwind. The interface is in English and Swedish.

> Demonstration project. It has had no legal or security review. Do not enter real data.
> Reports are encrypted on the server, so anyone who takes over the running server can read them.

## Status
A reporter can submit a report and get a receipt code. Still missing:
- Following a case with the receipt code (milestone 3).
- Any way for a case handler to read reports (milestone 4).
- Attachments.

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
3. Set `MASTER_KEY` and `RECEIPT_CODE_KEY` in `.env` to two different values, each from `openssl rand -hex 32`. Git Bash
   includes `openssl`. If you already have a `.env`, add them to it.
4. Run `docker compose up --build`.
5. Open http://localhost:8080.

Keep both keys safe, and never store them together with database backups:
- Without `MASTER_KEY`, stored reports can never be read again.
- Without `RECEIPT_CODE_KEY`, no receipt code works.

The site can only be reached from your own computer. http://localhost:8080/api/health/ready shows whether the API can
reach the database.

Stop with `docker compose down`. The database keeps the password it was first started with. To change it, run
`docker compose down --volumes`, which also deletes all data, and start again.

## Checks
Every pull request runs these checks in GitHub Actions ([ci.yml](.github/workflows/ci.yml)):

| Job | Checks | Run it locally |
|-----|--------|----------------|
| Backend | Formatting, Clippy, tests, `openapi.json` and `.sqlx` are up to date | In `backend/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` |
| Web | API client is up to date, formatting, lint, types, unit tests, build of every language | In `web/`: `npm run format:check`, `npm run lint`, `npx tsc -p e2e`, `npm test -- --watch=false`, `npm run build` |
| End-to-end and smoke | Browser tests with accessibility checks, behaviour when the database or API is down, no visitor data in logs, no readable reports in the database | Start Docker Compose, then `npm run e2e` in `web/` and `bash scripts/smoke.sh` in the root |

Before the first browser test, run `npx playwright install --only-shell chromium` in `web/`.
To refresh `openapi.json` and the API client, see the [web README](web/README.md#changing-the-api).
The smoke test stops the database and the API. Run `docker compose up -d` afterwards to start them again.
The browser tests and the smoke test leave test reports in the local database.

The backend tests need PostgreSQL, with its address in `DATABASE_URL`. The user must be allowed to create databases.
[ci.yml](.github/workflows/ci.yml) shows a setup with the `postgres:18-alpine` image.

After changing a query or a migration, install `sqlx-cli` 0.9.1, run this in `backend/` and commit `.sqlx`:

```bash
cargo sqlx migrate run --source crates/infrastructure/migrations
cargo sqlx prepare --workspace
```

[security.yml](.github/workflows/security.yml) searches the whole history for committed secrets, scans the code with
CodeQL and rejects new dependencies with serious known vulnerabilities. GitHub also blocks pushes with recognized secrets.
If a secret is ever committed, revoke it. Removing it from the code is not enough.

Known vulnerabilities in dependencies are checked every Monday and when a lock file changes
([audit.yml](.github/workflows/audit.yml)).

Dependabot opens pull requests for dependency updates every Monday, and for security fixes as soon as they are available
([dependabot.yml](.github/dependabot.yml)). Nothing is merged automatically.

## Milestones
1. Foundation: workspace, Angular with English and Swedish builds, Docker Compose, CI.
2. Submit a report and receive a receipt code, with encryption.
3. Follow-up with the code, and messages.
4. Case handler view, deadlines, passkeys.
5. Audit log, retention, DPIA template, accessibility review.

## Contributing
- Follow the [Git rules](docs/guidelines/code.md#git) and the [pull request template](docs/pull_request_template.md).
- Never include "Generated with Claude" or similar text in commits, pull requests or files, and never add Claude as a co-author.
