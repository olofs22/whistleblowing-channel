# Instructions for Claude Code

A whistleblowing channel: Rust (Axum, SQLx, PostgreSQL) and Angular with Tailwind. A portfolio project in a public repository.
Mistakes can expose a person, so prefer correct and simple over fast.

## Start here
1. Read `noted.md` if it exists. It is a local file with the current state and the next steps.
2. Follow the roles and working method in the guidelines below. Check for running sessions and open pull requests first.
3. Read the ADRs in `docs/adr/` that concern the task.

@docs/guidelines/ai-agents.md

## Rules that are easy to miss
- Everything in the repository is in English. Swedish appears only in translation files, the glossary and names of Swedish
  sources. The user may write in Swedish: answer in the same language.
- Never commit a real key or password. Never log or print report texts, messages, receipt codes, IP addresses or user agents.
- No "Generated with Claude" or similar text, and no Claude co-author, in commits, pull requests or files.
- Never commit to `main`. Work on a branch and open a pull request.
- Security rules and deadlines exist in one place. Do not design cryptography of our own.
- Never edit generated files: `backend/openapi.json`, `backend/.sqlx/` and `web/src/app/api/`. Generate them again.
- Do not claim more than has been verified, in the interface, the documentation or a report to the user.

## Guidelines
[Architecture](docs/guidelines/architecture.md) · [Code and Git](docs/guidelines/code.md) ·
[Design](docs/guidelines/design.md) · [Translation](docs/guidelines/translation.md)

## Checks
The [README](README.md#checks) lists every check and how to run it. If the backend tests cannot be linked on Windows, run them
in Docker with the Rust version in `backend/rust-toolchain.toml`.
