# 0007 Generate OpenAPI from Rust and TypeScript from OpenAPI

Status: Accepted · 2026-12-25

## Context
Types that are written twice drift apart.

## Decision
`utoipa` generates the specification, `backend/openapi.json`. `ng-openapi-gen` creates the Angular client from it in
`web/src/app/api/`. Both are committed.
Generated files are never edited. CI fails if they differ from a fresh generation.
Errors are returned as `application/problem+json` (RFC 9457) with a stable `code` field, which the frontend
translates (see [ADR 0010](0010-internationalization.md)).

## Alternatives
Handwritten services, or GraphQL.

## Consequences
One more step after every API change. The commands are in the [web README](../../web/README.md#changing-the-api).
