# 0011 Bind the case key to the receipt code

Status: Accepted · 2026-12-25, dates added the same day

## Context
[ADR 0004](0004-encryption.md) binds the encrypted fields to the case ID. A reporter opens a case with a receipt code,
which is stored as a hash ([ADR 0005](0005-anonymous-reporter.md)).

## Decision
The encrypted case key is bound to the case ID, the hash of the receipt code and the date the report was received, as
associated data. A case key only opens for the code that the case was created with. A message is bound to the date it was
sent, in addition to its author and number. This adds to ADR 0004, which still applies.

The dates are not secret, but the deadlines are calculated from them. A changed date is an error, not a false deadline.

## Alternatives
Binding the case key to the case ID only: simpler, but the encryption does not cover which code belongs to the case.

## Consequences
A case cannot get a new receipt code unless its case key is encrypted again. The same is true for the date.
Deleting the last message of a case in the database is not noticed. That needs the audit log
([ADR 0008](0008-audit-log.md)).
Cases created before this change can no longer be opened. No real data existed then.
