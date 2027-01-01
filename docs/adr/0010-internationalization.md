# 0010 English source text, translated with Angular's built-in i18n

Status: Accepted · 2026-12-25

## Context
All code and documentation is in English. The site must also be available in proper Swedish, since reporters and
case handlers work in Sweden. Hard-coded or missing translations are especially harmful in a sensitive flow.

## Decision
- English (`en`) is the source language. Swedish (`sv`) is a translation in `web/src/locale/messages.sv.xlf`.
- We use `@angular/localize`: `i18n` attributes in templates and `$localize` in TypeScript, with custom message IDs.
- One build per locale, served at `/en/` and `/sv/`. A missing translation fails the build.
- Plurals use ICU expressions. Dates and numbers use Angular's locale-aware pipes.
- The backend returns no user-facing text. It returns stable codes (`case_not_found`), and the frontend translates them.
- System messages, such as an acknowledgement, are stored as a template key with parameters and rendered in the reader's
  language. Free text written by people is never machine-translated. Changed for acknowledgements by
  [ADR 0012](0012-acknowledgement-and-feedback.md): they are free text that the case handler sends.

## Alternatives
- A runtime library such as Transloco: switches language without a reload, but adds a dependency, and missing keys
  are easier to miss until runtime.
- Translation in the backend: spreads interface text across two codebases.

## Consequences
Switching language reloads the page, which would lose an unfinished report. The language is therefore chosen before the
form starts, and switching later shows a warning. Drafts are not saved in browser storage.
Adding a language means adding one translation file and one build configuration.
See the [translation guidelines](../guidelines/translation.md).
