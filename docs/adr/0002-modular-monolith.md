# 0002 Modular monolith with ports and adapters

Status: Proposed · 2026-12-25

## Context
One developer, a small domain and high demands on testability.

## Decision
One Cargo workspace with four crates. Dependencies point inwards:

    api ─────────────► application ──► domain
    infrastructure ──► application

`api` is also the composition root: it wires in `infrastructure` at startup. `domain` performs no I/O.

## Alternatives
- Microservices: operational cost with no benefit here.
- A single crate: the compiler cannot enforce the boundaries.

## Consequences
Domain rules can be tested without a database. The price is some mapping between layers.
