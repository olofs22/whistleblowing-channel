# Design guidelines

Reporters may be worried. The interface should be calm, clear and honest.

## Principles
1. One thing per step: what happened, where and when, name, review, receipt code. Attachments are planned.
2. Plain language. Explain what happens next.
3. Collect only what is needed. Giving a name is optional and never preselected.
4. Do not promise more than the system delivers. Never write "completely anonymous".
5. Status is shown with text and an icon, never with color alone.
6. Layouts must handle longer translations. No fixed widths on buttons or labels.

## Tokens
[web/src/styles.css](../../web/src/styles.css) is the source for all tokens, including shadows and motion. The colors are:

| Token | Value | Use |
|-------|-------|-----|
| `brand-400` | `#55DDFF` | Surfaces only |
| `brand-100` | `#E0F8FF` | Light surfaces |
| `brand-700` | `#00617D` | Links, on white or `brand-100` |
| `ink` | `#0B2A36` | Text and buttons, on every light surface |
| `ink-soft` | `#4A6572` | Less important text, on white or `brand-100` |
| `sun-300` | `#FFD23F` | Decoration only, such as the ball in the whistle |
| `warning-100`, `warning-800` | see the file | Warnings: surface and text |
| `danger-100`, `danger-800` | see the file | Errors: surface and text |

- White on `brand-400` has a contrast of only 1.6:1, and `brand-700` on it 4.4:1. Text on `brand-400` is always `ink` (9.4:1).
- Lines and icons that carry meaning never use `brand-400` alone.

Components use tokens, not one-off hex values. Repeated class lists become a component, not `@apply`.

## Fonts
Atkinson Hyperlegible Next for text and Atkinson Hyperlegible Mono for receipt codes (license OFL-1.1). They are drawn to
keep similar characters apart, which matters when someone writes down a receipt code.
The fonts are served from our own origin, never from a font service ([ADR 0009](../adr/0009-angular-tailwind.md)).

## Depth and motion
- Shadows are tinted like the brand color, not gray. Use the shadow tokens.
- Motion runs once, when something appears or the user moves on. Nothing loops.
- With `prefers-reduced-motion`, nothing moves and everything still works.
- Use playful shapes for buttons, message bubbles and decorative illustrations.
- Keep important information upright, easy to read and immediately visible. Give warnings, errors and privacy
  notices clear visual emphasis. Avoid tilts and entrance animations on these notices.
- Decoration, such as the whistle and its rings on the start page, is hidden from screen readers.

## Components
Built, in `web/src/app/shared/ui`:

| Component | Purpose |
|-----------|---------|
| `uiButton` | Look of buttons, and of links that start something |
| `ui-text-field` | Text with label, hint and error, on one or several lines |
| `ui-language-switcher` | Links to the same page in the other languages |
| `ui-page` | The readable column that holds a page's content |
| `h1[uiTitle]` | Main heading, which can receive focus |
| `ui-whistle` | Decoration: a whistle that shakes once |
| `ui-progress` | Colored bar for progress. The step must also be given as text |

Planned: card, deadline badge, timeline, dialog, empty state and alert.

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
