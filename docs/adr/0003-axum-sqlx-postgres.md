# 0003 Axum, SQLx and PostgreSQL

Status: Proposed · 2026-12-25

## Context
We want a fast, type-safe backend with explicit SQL.

## Decision
Axum for HTTP, SQLx with compile-time checked queries and migrations, and PostgreSQL as the database.

## Alternatives
- Actix Web: comparable, but Axum builds directly on Tower middleware.
- SeaORM or Diesel: more abstraction than the domain needs.

## Consequences
SQL is written by hand. The offline query data from `cargo sqlx prepare` must be kept up to date, and CI checks it.
