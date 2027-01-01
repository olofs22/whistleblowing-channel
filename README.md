# Whistleblowing channel (portfolio project)

Rust (Axum, SQLx, PostgreSQL) and Angular with Tailwind. The interface is in English and Swedish.

> Demonstration project. It has had no legal or security review. Do not enter real data.
> Reports are encrypted on the server, so anyone who takes over the running server can read them.

## The idea
Someone who sees misconduct at work may stay silent out of fear of being found out. Swedish employers with 50 or more
employees must offer an internal reporting channel ([requirement R1](docs/research/01-legal-requirements.md)), but a
channel is only useful if people dare to use it.

This project explores how such a channel can be built so that trust does not rest on promises alone:
- **No account.** A receipt code is the only way back to a case.
- **Honest about limits.** The site says what it cannot protect against, such as an employer's network. It never promises
  complete anonymity.
- **Deadlines from the statute** are calculated in one place and tested. Only something the reporter can read counts as
  an acknowledgement or feedback ([ADR 0012](docs/adr/0012-acknowledgement-and-feedback.md)).
- **Every important choice is written down** in an [architecture decision record](docs/adr/), with its drawbacks.

It is a portfolio project for private employers. It is not a product, and not legal advice.

## Why Rust
The backend handles text that could expose someone, so mistakes should be found before the program runs.

- **Secrets are hard to leak by accident.** Types for keys, receipt codes and reports have no debug output, or one that
  hides the content. The key type erases its value from memory when it is dropped.
- **Errors are visible.** A function that can fail says so in its type, and Clippy rejects `unwrap` and `expect` outside
  tests.
- **Memory safety without a garbage collector.** Our own code may not use `unsafe`.
- **SQL is checked against the real schema** when the code is compiled ([ADR 0003](docs/adr/0003-axum-sqlx-postgres.md)).
- **Boundaries are enforced.** The domain rules are a crate of their own, without any dependency on the database or the web server
  ([ADR 0002](docs/adr/0002-modular-monolith.md)).
- **Small attack surface.** The API is one program in an image without a shell or package manager.
- **Frugal and fast.** The API used about 5 MB of memory when idle in a local test, so a small and cheap server should be
  enough. No garbage collector pauses the program. This is a bonus: a reporting channel has little traffic, so safety was
  the main reason. Speed has not been measured or compared with other languages.

The price is slower builds, a steeper learning curve and more code for simple things. Rust does not prevent errors in
logic or design either, which is why there are tests and reviews.

## Security, confidentiality and GDPR
This is how the design relates to the rules. It is not a claim of compliance: no lawyer or independent security expert has
reviewed it. The details are in the [threat model](docs/research/02-security-and-prior-art.md#threat-model) and the
[legal requirements](docs/research/01-legal-requirements.md).

### Security
| Protection | How |
|------------|-----|
| Reports in a stolen database cannot be read | Every case has its own key, encrypted with a master key kept outside the database ([ADR 0004](docs/adr/0004-encryption.md)) |
| Receipt codes cannot be guessed or read | 100 random bits. Only a keyed hash is stored ([ADR 0005](docs/adr/0005-anonymous-reporter.md)) |
| Changed data is noticed | The encryption covers the receipt code, the dates, and the sender, kind and order of messages. If one is changed in the database, the case gives an error instead of false information ([ADR 0011](docs/adr/0011-bind-case-key-to-receipt-code.md)) |
| Visitors are not traced | No IP address or browser details in logs or database. Only the date of a report is stored, not the time |
| Hostile content cannot run | Strict Content Security Policy, and no scripts or fonts from other domains |
| Floods are slowed down | Rate limits, with addresses in memory only. A reporter can send at most 200 messages per case |
| Shared computers | The back button does not bring back an open case, a report or a receipt code after leaving the site. Tested with an open case, in Chromium only |

**What it does not protect against:** someone who takes over the running server, a monitored device or network, or a report
whose content reveals who wrote it. Dates, the length of texts, and the sender and kind of
messages can be read in the database. Someone who can write to it can delete the last messages of a case without a trace
until there is an audit log.

### Confidentiality
The Whistleblower Act has a duty of confidentiality about identities (R13), and only designated people may have access (R9).
- **Built:** encryption, and a name is optional.
- **Built:** invited handlers use passkeys. Reading or answering a report requires an active handler session
  and assignment to that case. Administrators cannot read reports through this path
  ([ADR 0006](docs/adr/0006-case-handler-authentication.md)).
- **Planned:** a log of who did what
  ([ADR 0008](docs/adr/0008-audit-log.md)).

The public sector follows the Public Access to Information and Secrecy Act instead, and is outside version 1.

### GDPR
Reports can contain sensitive data about the reporter, the accused and others. Encrypted data is still personal data.

| Principle | In this project | State |
|-----------|-----------------|-------|
| Data minimization (Art. 5) | Few fields, optional name, no visitor data | Built |
| Data protection by design (Art. 25) and security (Art. 32) | See above | Partly built |
| Storage limitation (Art. 5) | Deletion at most 2 years after a case is closed (R11) | Milestone 5 |
| Impact assessment (Art. 35) and record of processing (Art. 30) | Templates | Milestone 5 |
| Rights of the people concerned (Art. 12–22) | Not designed yet. Access must be weighed against the reporter's confidentiality | Open question |

An employer that ran the service would be the controller, and would need its own legal assessment.

## Status
A reporter can submit a report, open the case with the receipt code, see the deadlines and send messages.
Invited case handlers can sign in, see their assigned cases with the nearest deadline first, read reports, send replies,
acknowledge receipt and give feedback.
Still missing:
- Reminders before a deadline. A case that nobody is assigned to gets no acknowledgement.
- Attachments.

## Documentation
- [Legal requirements](docs/research/01-legal-requirements.md)
- [Security, prior art and features](docs/research/02-security-and-prior-art.md)
- [Architecture decision records](docs/adr/)
- Guidelines: [architecture](docs/guidelines/architecture.md), [code](docs/guidelines/code.md),
  [design](docs/guidelines/design.md), [translation](docs/guidelines/translation.md),
  [AI agents](docs/guidelines/ai-agents.md)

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

### Try staff sign-in locally

Use demo accounts only. With Compose running, generate a random 64-character hexadecimal string
in a password manager and keep it for the next two steps.

1. Run `node scripts/invite-handler.mjs` from the repository root. Paste the string at the hidden
   prompt. The command creates a handler without case assignments and displays the account ID.
2. Within ten minutes, open [English](http://localhost:8080/en/staff) or
   [Swedish](http://localhost:8080/sv/staff). Enter the ID, select **Create my first passkey**
   and paste the same string into the invitation field. Follow the browser prompt.
3. Keep the account ID for later sign-ins. Discard the used invitation. Sign out before leaving.

Use `localhost` for staff sign-in. The default `STAFF_ORIGIN` is `http://localhost:8080`.
For another host, set the exact HTTPS origin without a trailing slash before enrolling.
Changing the relying party domain affects which passkeys the browser offers.
The demo supports one passkey per account. There is no password fallback or recovery UI.

The Chromium passkey test inserts a temporary handler into a **disposable local Compose database**.
Set `PASSKEY_TEST_DB` to that database container ID and run `npx playwright test passkey.spec.ts`
alone from `web/` with no other submissions in progress. CI runs this separately with a virtual authenticator.

### Try the dashboard

1. Submit a fictional report in a separate browser profile. Keep the receipt code with the reporter.
2. From the project root, run `node scripts/assign-case.mjs` as the local Compose operator. It lists
   unassigned case IDs and receipt dates. Choose a case ID and enter the invited handler's account ID.
   The command grants access immediately. Use only a handler who can review that case independently.
3. Refresh the staff page. Cases appear oldest first. Open the assigned case to read its report,
   optional details and messages. Send a reply, then use the reporter's receipt code in the other
   profile to check delivery. Refresh the case to see subsequent messages.

The dashboard checks assignments while visible every 30 seconds and when returning to the tab.
If a check fails, the cases are hidden. The open case and an unsent reply are kept until a check succeeds,
and cleared if the session has ended or the assignment is gone.
Every case read and reply checks access on the server. Sign out on shared devices.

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

### Why each check exists
A mistake here can expose a person, and tests that someone has to remember to run are forgotten. The checks run on every
pull request, and `main` only accepts a pull request when the required ones are green.

| Check | Why | Required |
|-------|-----|----------|
| Formatting and lint | Reviews can be about content. ESLint also stops `console.log`, text without a translation and inaccessible templates | Yes |
| Backend tests, with a real PostgreSQL | Wrong deadlines or broken encryption must never reach `main` | Yes |
| `openapi.json`, API client and `.sqlx` are up to date | Backend, web and database cannot drift apart unnoticed | Yes |
| Web unit tests, and a build of every language | A missing translation stops the build | Yes |
| Browser tests with axe | The parts work together, by keyboard and on small screens. axe finds some accessibility faults, not all | Yes |
| Smoke test | Failures are handled, and neither logs nor database reveal a visitor or a report | Yes |
| Secrets ([security.yml](.github/workflows/security.yml)) | Gitleaks searches the whole history, because a deleted key can still be read there | Yes |
| New dependencies | Stops packages with serious known vulnerabilities before they are added | Yes |
| CodeQL | Looks for insecure patterns in Rust, TypeScript and the workflows | Yes |
| Dependency audit ([audit.yml](.github/workflows/audit.yml)) | Finds new vulnerabilities in packages already in use, every day and when a lock file changes | No, so that a new advisory does not block unrelated work |
| [Dependabot](.github/dependabot.yml) | Proposes security fixes as soon as they are available, without waiting. Ordinary updates come on Mondays, and new releases wait 7 days, because a hijacked package is usually the newest version | Nothing is merged automatically |

GitHub also blocks pushes with recognized secrets. If a secret is ever committed, revoke it. Removing it from the code is
not enough.

If a version in use turns out to be compromised, there may be no fixed version to update to. Go back to a safe version or
remove the package, and replace every key it could have read.

**Green does not mean secure.** The checks cannot judge a design, the law or the quality of a translation. A review of the
encryption found a weakness that every check had passed. It was fixed before the merge.

## Milestones
1. Foundation: workspace, Angular with English and Swedish builds, Docker Compose, CI. **Done.**
2. Submit a report and receive a receipt code, with encryption. **Done.**
3. Follow-up with the code, and messages. **Done.**
4. Case handler view, deadlines, passkeys. **Done.**
5. Audit log, retention, DPIA template, accessibility review.

## How AI agents are used
The project is built with several Claude Code sessions that have separate roles, led by one person.

| Role | Does | Does not |
|------|------|----------|
| Code | Writes features and tests, and fixes findings | Review its own work |
| Git and docs | Commits, opens pull requests, updates documentation and decision records | Change features |
| Review | Reads the code, tries to break it in an environment of its own, checks the fixes | Fix the code it reviews |

- **A person decides** what is built, what is merged, and everything that is public, costs money or is hard to undo.
- **Agents do not trust each other blindly.** The reviewer checks claims against the code, and an agent's message never
  counts as the person's approval.
- **An AI review is not an independent audit.** The sessions use the same kind of model and can miss the same things.

The working method is described in the [guidelines for AI agents](docs/guidelines/ai-agents.md). New sessions get it through
[CLAUDE.md](CLAUDE.md).

## Contributing
- Follow the [Git rules](docs/guidelines/code.md#git) and the [pull request template](docs/pull_request_template.md).
- Never include "Generated with Claude" or similar text in commits, pull requests or files, and never add Claude as a co-author.
