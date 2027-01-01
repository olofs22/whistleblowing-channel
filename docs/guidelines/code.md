# Code guidelines

## Language
Everything in the repository is in English: code, comments, tests, commits, pull requests and documentation.
Swedish appears only in translation files, the glossary and names of Swedish sources.

## General
- Name things after the domain: `Case`, `Acknowledgement`, `FeedbackDeadline`.
- Comments explain why.
- Reuse code when the same rule repeats, not merely when code looks alike. Abstract on the third occurrence.
- Security rules and deadlines exist in exactly one place.

## Rust
- `cargo fmt --check` and `cargo clippy -- -D warnings` in CI.
- No `unwrap` or `expect` outside tests and startup. Unsafe code is forbidden (`#![forbid(unsafe_code)]`).
- `thiserror` for library errors.
- Newtypes for IDs. Secrets use types that do not print their value in `Debug`.

### Deadlines in one place

```rust
use chrono::{Days, Months, NaiveDate};

/// Swedish Whistleblower Act (2021:890), Ch. 5 § 8.
pub fn acknowledgement_due(received: NaiveDate) -> NaiveDate {
    received + Days::new(7)
}

pub fn feedback_due(received: NaiveDate, acknowledged: Option<NaiveDate>) -> NaiveDate {
    // A late acknowledgement gives no extra time (ADR 0012).
    let latest_start = acknowledgement_due(received);
    acknowledged.map_or(latest_start, |day| day.min(latest_start)) + Months::new(3)
}
```

Dates are in Swedish time (`Europe/Stockholm`). The `Clock` adapter converts from UTC.

### State that carries its own data

```rust
pub enum CaseStatus {
    Received,
    /// `None` when no acknowledgement was sent, for example because the reporter declined it.
    Investigating { acknowledged_on: Option<NaiveDate> },
    Closed { on: NaiveDate },
}
```

A closed case always has a closing date, so the deletion date can always be calculated.

## Angular
- Standalone components, `ChangeDetectionStrategy.OnPush`, signals for local state.
- Container components fetch data. Presentational components take `input()` and emit `output()`.
- TypeScript `strict`, no `any`.
- `npm run lint` in CI. It rejects text without a translation ID, inaccessible templates and `console.log`.
- No hard-coded user-facing text. See the [translation guidelines](translation.md).
- No report text or receipt code in `localStorage`, URLs or the console.

### A reusable, translatable component

```ts
@Component({
  selector: 'ui-deadline-badge',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <span class="rounded-full px-2 py-0.5 text-sm font-medium" [class]="tone()">
      @if (daysLeft() < 0) {
        <ng-container i18n="@@deadline.overdue">{daysOverdue(), plural,
          =1 {1 day overdue} other {{{ daysOverdue() }} days overdue}}</ng-container>
      } @else {
        <ng-container i18n="@@deadline.remaining">{daysLeft(), plural,
          =0 {Due today} =1 {1 day left} other {{{ daysLeft() }} days left}}</ng-container>
      }
    </span>
  `,
})
export class DeadlineBadge {
  readonly daysLeft = input.required<number>();

  protected readonly daysOverdue = computed(() => -this.daysLeft());

  protected readonly tone = computed(() => {
    const days = this.daysLeft();
    if (days < 0) return 'bg-danger-100 text-danger-800';
    if (days <= 2) return 'bg-warning-100 text-warning-800';
    return 'bg-brand-100 text-ink';
  });
}
```

The server calculates the deadline. The component only displays the result.

## Git
- Commit every completed step of the work before starting the next one. Each commit holds one logical change.
- Messages follow [Conventional Commits](https://www.conventionalcommits.org/): `type(scope): summary`, in the imperative.
  - Types: `feat`, `fix`, `docs`, `test`, `refactor`, `build`, `ci`, `chore`.
  - Scopes: a crate (`domain`, `application`, `infrastructure`, `api`), `backend`, `web` or `docs`. Optional.
  - Example: `feat(domain): calculate statutory deadlines`. Explain why in the body when the summary is not enough.
- Never commit directly to `main`. Work on a branch such as `feat/submit-report` and open a pull request.
- Describe every pull request with the [pull request template](../pull_request_template.md). Tick only what has been verified.
- One pull request per feature, linked to a requirement (R1–R13) or an ADR. Explain in the summary if it has to be broader.

## Definition of done
Tests pass, no warnings, keyboard navigation works, no personal data in logs, all text translated, documentation updated.
