# 0007 Generate OpenAPI from Rust and TypeScript from OpenAPI

Status: Proposed · 2026-12-25

## Context
Types that are written twice drift apart.

## Decision
`utoipa` generates the specification. A generator creates the Angular client in `web/src/app/api/`.
Generated files are never edited. CI fails if they differ from a fresh generation.
Errors are returned as `application/problem+json` (RFC 9457) with a stable `code` field, which the frontend
translates (see [ADR 0010](0010-internationalization.md)).

## Alternatives
Handwritten services, or GraphQL.

## Consequences
One more build step. The generator will be chosen once the toolchain has been tried out.
