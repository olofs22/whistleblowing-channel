# 0008 Hash-chained audit log

Status: Proposed · 2026-12-25

## Context
We want to show who did what, and to detect tampering.

## Decision
An append-only table. Each row has `hash = SHA-256(prev_hash || canonical event)`.
The application's database role has no UPDATE or DELETE permission on the table.
The log contains IDs and event types, never report text or names, so deleting a case does not break the chain.

## Alternatives
A plain log file, or database triggers without a chain.

## Consequences
Writes to the chain must be serialized. Anyone able to rewrite the whole table can recompute the chain, so the latest
hash should be exported regularly. The DPIA must cover how long the pseudonymous IDs in the log may be kept.
