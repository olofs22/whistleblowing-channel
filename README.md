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

## Checks
Every pull request runs these checks in GitHub Actions ([ci.yml](.github/workflows/ci.yml)):

| Job | Checks | Run it locally |
|-----|--------|----------------|
| Backend | Formatting, Clippy, tests, `openapi.json` is up to date | In `backend/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` |
| Web | API client is up to date, formatting, lint, types, unit tests, build of every language | In `web/`: `npm run format:check`, `npm run lint`, `npx tsc -p e2e`, `npm test -- --watch=false`, `npm run build` |
| End-to-end and smoke | Browser tests with accessibility checks, behaviour when the database or API is down, no visitor data in logs | Start Docker Compose, then `npm run e2e` in `web/` and `bash scripts/smoke.sh` in the root |

Before the first browser test, run `npx playwright install --only-shell chromium` in `web/`.
To refresh `openapi.json` and the API client, see the [web README](web/README.md#changing-the-api).
The smoke test stops the database and the API. Run `docker compose up -d` afterwards to start them again.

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
