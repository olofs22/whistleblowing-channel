# Web

Angular application with one build per language ([ADR 0010](../docs/adr/0010-internationalization.md)).

| Command                | Purpose                                                                 |
| ---------------------- | ----------------------------------------------------------------------- |
| `npm start`            | Development server in English, at `http://localhost:4200/en/`           |
| `npm run start:sv`     | Development server in Swedish, at `http://localhost:4200/sv/`           |
| `npm run build`        | Production build of every language, in `dist/web/browser/`              |
| `npm test`             | Unit tests                                                              |
| `npm run lint`         | ESLint, including accessibility and missing translation IDs             |
| `npm run e2e`          | Browser tests against the running Docker Compose environment            |
| `npm run extract-i18n` | Writes the source messages to `src/locale/messages.xlf` (not committed) |
| `npm run format`       | Formats the code                                                        |

The development server serves one language at a time, so the language links only work in a full build.

## Changing text

1. Edit the English text in the template or in `$localize`, and give new messages an ID.
2. Run `npm run extract-i18n` and copy new or changed messages to `src/locale/messages.sv.xlf`.
3. Add the Swedish text in `<target>`. A missing translation fails the build.

See the [translation guidelines](../docs/guidelines/translation.md).
