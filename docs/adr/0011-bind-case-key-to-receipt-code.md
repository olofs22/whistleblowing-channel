# 0011 Bind the case key to the receipt code

Status: Accepted · 2026-12-25

## Context
[ADR 0004](0004-encryption.md) binds the encrypted fields to the case ID. A reporter opens a case with a receipt code,
which is stored as a hash ([ADR 0005](0005-anonymous-reporter.md)).

## Decision
The encrypted case key is bound to both the case ID and the hash of the receipt code, as associated data.
A case key only opens for the code that the case was created with. This adds to ADR 0004, which still applies.

## Alternatives
Binding the case key to the case ID only: simpler, but the encryption does not cover which code belongs to the case.

## Consequences
A case cannot get a new receipt code unless its case key is encrypted again.
Cases created before this change can no longer be opened. No real data existed then.
