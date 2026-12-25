# Design guidelines

Reporters may be worried. The interface should be calm, clear and honest.

## Principles
1. One thing per step: what happened, where and when, attachments, review, receipt code.
2. Plain language. Explain what happens next.
3. Collect only what is needed. Giving a name is optional and never preselected.
4. Do not promise more than the system delivers. Never write "completely anonymous".
5. Status is shown with text and an icon, never with color alone.
6. Layouts must handle longer translations. No fixed widths on buttons or labels.

## Tokens

```css
@import "tailwindcss";

@theme {
  --color-brand-600: oklch(0.45 0.12 255);
  --color-brand-700: oklch(0.38 0.11 255);
  --color-neutral-100: oklch(0.96 0.005 255);
  --color-neutral-800: oklch(0.28 0.01 255);
  --color-warning-100: oklch(0.95 0.06 85);
  --color-warning-800: oklch(0.42 0.09 70);
  --color-danger-100: oklch(0.94 0.04 25);
  --color-danger-800: oklch(0.42 0.15 27);
}
```

Components use tokens, not one-off hex values. Repeated class lists become a component, not `@apply`.

## Components in version 1
`ui-button`, `ui-field` (label, hint, error), `ui-stepper`, `ui-card`, `ui-deadline-badge`,
`ui-timeline`, `ui-dialog`, `ui-empty-state`, `ui-alert`, `ui-language-switcher`.

## Accessibility (target: WCAG 2.2 AA)
- Everything works by keyboard and has visible focus.
- Every field has a label. Errors are linked with `aria-describedby`.
- Focus moves to the heading on each new step.
- The page's `lang` attribute matches the displayed language.
- Click targets are at least 24×24 px. Test at 320 px width and 200% zoom.

## Copy examples (English source text)
- Receipt code: "Save this code now. It is shown only once and cannot be recovered."
- Anonymity: "We do not store your IP address. Your employer's network may still show that you visited this site.
  Use a private device and network if this worries you."
- Files: "This file may contain details about who created it. Do you want us to remove them?"
- Wrong code: "We cannot find a case with that code."
