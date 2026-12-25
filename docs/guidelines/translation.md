# Translation guidelines

The decision is recorded in [ADR 0010](../adr/0010-internationalization.md).

## Rules
1. Write the source text in English, in the template or with `$localize`.
2. Give every message a stable ID (`@@feature.message`), and a description when the context is unclear.
3. Never build sentences by joining strings. Use placeholders and ICU plurals.
4. Translate the meaning, not word by word. Swedish text should read as if it had been written in Swedish.
5. Translate `aria-label`, `title`, `alt`, page titles and error messages too.
6. A Swedish speaker reviews every change to `messages.sv.xlf`. Legal wording is checked against the statute.

## Example

```html
<h1 i18n="Heading on the receipt page|@@receipt.title">Save your receipt code</h1>
```

```ts
const errorMessages: Record<string, string> = {
  case_not_found: $localize`:@@error.caseNotFound:We cannot find a case with that code.`,
};
```

```xml
<trans-unit id="receipt.title" datatype="html">
  <source>Save your receipt code</source>
  <target>Spara din kvittokod</target>
</trans-unit>
```

## Glossary
Use the same term everywhere.

| English (code and source text) | Swedish (interface) |
|--------------------------------|---------------------|
| report | rapport |
| reporter | rapporterande person |
| case | ärende |
| case handler | handläggare |
| acknowledgement | bekräftelse |
| feedback | återkoppling |
| follow-up | uppföljning |
| receipt code | kvittokod |
| deadline | tidsfrist |
| retention / deletion | bevarande / gallring |
| duty of confidentiality | tystnadsplikt |
| retaliation | repressalier |
| conflict of interest | jäv |
| Whistleblower Act | visselblåsarlagen |
