import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  Injector,
  afterNextRender,
  computed,
  inject,
  signal,
  viewChild,
} from '@angular/core';
import { Api } from '../../api/api';
import { submitReport } from '../../api/functions';
import { UnsavedWork } from '../../core/unsaved-work.guard';
import { lengthError } from '../../shared/length-error';
import { Button } from '../../shared/ui/button';
import { Page } from '../../shared/ui/page';
import { Progress } from '../../shared/ui/progress';
import { TextField } from '../../shared/ui/text-field';
import { Title } from '../../shared/ui/title';
import { Receipt } from './receipt';
import { emptyError, submitErrorMessage } from './report-errors';

const STEPS = ['what', 'where', 'name', 'review'] as const;
type Step = (typeof STEPS)[number];

/** The report exists only in this component's memory, never in the URL or browser storage. */
@Component({
  selector: 'app-report-page',
  imports: [Button, Page, Progress, Receipt, TextField, Title],
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { '(window:beforeunload)': 'warnBeforeUnload($event)' },
  template: `
    @if (receiptCode(); as code) {
      <ui-page>
        <h1 #heading uiTitle i18n="@@receipt.title">Save your receipt code</h1>
        <app-receipt [code]="code" (codeSaved)="codeSaved.set($event)" />
      </ui-page>
    } @else {
      <ui-progress [value]="stepNumber()" [max]="stepCount" />
      <ui-page>
        <p
          class="mb-2 text-base text-ink-soft"
          i18n="Progress in the report form|@@report.progress"
        >
          Step {{ stepNumber() }} of {{ stepCount }}
        </p>
        <form
          novalidate
          [style.--step-from]="stepFrom()"
          (submit)="$event.preventDefault(); next()"
        >
          @switch (step()) {
            @case ('what') {
              <div class="animate-step">
                <h1 #heading uiTitle i18n="@@report.what.title">What happened?</h1>
                <ui-text-field
                  class="mt-8 block"
                  fieldId="what-happened"
                  label="Describe what happened"
                  i18n-label="@@report.what.label"
                  hint="Write in your own words. Leave out personal details that do not matter."
                  i18n-hint="@@report.what.hint"
                  [rows]="10"
                  [error]="whatError()"
                  [(value)]="whatHappened"
                />
              </div>
            }
            @case ('where') {
              <div class="animate-step">
                <h1 #heading uiTitle i18n="@@report.where.title">Where and when did it happen?</h1>
                <ui-text-field
                  class="mt-8 block"
                  fieldId="where-and-when"
                  label="Place and time (optional)"
                  i18n-label="@@report.where.label"
                  hint="An approximate answer is fine."
                  i18n-hint="@@report.where.hint"
                  [error]="whereError()"
                  [(value)]="whereAndWhen"
                />
              </div>
            }
            @case ('name') {
              <div class="animate-step">
                <h1 #heading uiTitle i18n="@@report.name.title">Do you want to give your name?</h1>
                <ui-text-field
                  class="mt-8 block"
                  fieldId="reporter-identity"
                  label="Name or contact details (optional)"
                  i18n-label="@@report.name.label"
                  hint="Leave this empty if you do not want to say who you are. The content of your report can still reveal it."
                  i18n-hint="@@report.name.hint"
                  [rows]="2"
                  [error]="nameError()"
                  [(value)]="reporterIdentity"
                />
              </div>
            }
            @case ('review') {
              <div class="animate-step">
                <h1 #heading uiTitle i18n="@@report.review.title">Check your report</h1>
                <p class="mt-4" i18n="@@report.review.description">
                  Nothing has been sent yet. You cannot change the report after you send it.
                </p>
                <dl class="mt-8">
                  <dt class="font-bold" i18n="@@report.review.what">What happened</dt>
                  <dd class="mt-1 mb-6 wrap-break-word">
                    <span class="whitespace-pre-wrap">{{ whatHappened().trim() }}</span>
                  </dd>
                  <dt class="font-bold" i18n="@@report.review.where">Where and when</dt>
                  <dd class="mt-1 mb-6 wrap-break-word">
                    <span class="whitespace-pre-wrap">{{ whereAndWhen().trim() || notGiven }}</span>
                  </dd>
                  <dt class="font-bold" i18n="@@report.review.name">Name or contact details</dt>
                  <dd class="mt-1 mb-6 wrap-break-word">
                    <span class="whitespace-pre-wrap">{{
                      reporterIdentity().trim() || notGiven
                    }}</span>
                  </dd>
                </dl>
              </div>
            }
          }
          @if (submitError(); as message) {
            <p role="alert" class="mt-4 rounded-2xl bg-danger-100 p-4 text-danger-800">
              {{ message }}
            </p>
          }
          <div class="mt-8 flex flex-wrap gap-4">
            @if (step() !== 'what') {
              <button
                uiButton
                variant="secondary"
                type="button"
                [disabled]="sending()"
                (click)="back()"
                i18n="@@report.back"
              >
                Back
              </button>
            }
            @if (step() !== 'review') {
              <button uiButton type="submit" i18n="@@report.next">Continue</button>
            } @else if (sending()) {
              <button uiButton type="submit" disabled i18n="@@report.sending">Sending…</button>
            } @else {
              <button uiButton type="submit" i18n="@@report.send">Send the report</button>
            }
          </div>
        </form>
      </ui-page>
    }
  `,
})
export class ReportPage implements UnsavedWork {
  private readonly api = inject(Api);
  private readonly injector = inject(Injector);
  private readonly heading = viewChild<ElementRef<HTMLElement>>('heading');

  protected readonly step = signal<Step>('what');
  protected readonly stepCount = STEPS.length;
  protected readonly stepNumber = computed(() => STEPS.indexOf(this.step()) + 1);

  /** The side that the next step comes from. */
  protected readonly stepFrom = signal('1rem');

  protected readonly notGiven = $localize`:@@report.review.notGiven:Not given`;

  protected readonly whatHappened = signal('');
  protected readonly whereAndWhen = signal('');
  protected readonly reporterIdentity = signal('');

  /** Errors are shown once the reporter tries to continue, not while they are still writing. */
  private readonly attempted = signal(false);
  protected readonly whatError = this.errorWhenAttempted(
    () => emptyError(this.whatHappened()) ?? lengthError(this.whatHappened(), 20_000),
  );
  protected readonly whereError = this.errorWhenAttempted(() =>
    lengthError(this.whereAndWhen(), 2_000),
  );
  protected readonly nameError = this.errorWhenAttempted(() =>
    lengthError(this.reporterIdentity(), 500),
  );

  protected readonly sending = signal(false);
  protected readonly submitError = signal<string | undefined>(undefined);
  protected readonly receiptCode = signal<string | undefined>(undefined);
  protected readonly codeSaved = signal(false);

  /** Leaving would lose a text or a receipt code that cannot be recovered. */
  hasUnsavedWork(): boolean {
    if (this.receiptCode()) return !this.codeSaved();
    return [this.whatHappened(), this.whereAndWhen(), this.reporterIdentity()].some((text) =>
      text.trim(),
    );
  }

  protected warnBeforeUnload(event: BeforeUnloadEvent): void {
    if (this.hasUnsavedWork()) event.preventDefault();
  }

  protected next(): void {
    if (this.sending()) return;
    if (this.step() === 'review') {
      void this.send();
      return;
    }
    this.attempted.set(true);
    const error = { what: this.whatError, where: this.whereError, name: this.nameError }[
      this.step() as Exclude<Step, 'review'>
    ]();
    if (!error) this.move(1);
  }

  protected back(): void {
    this.move(-1);
  }

  private move(change: 1 | -1): void {
    this.attempted.set(false);
    this.submitError.set(undefined);
    this.stepFrom.set(`${change}rem`);
    this.step.update((step) => STEPS[STEPS.indexOf(step) + change]);
    this.focusHeading();
  }

  private async send(): Promise<void> {
    this.sending.set(true);
    this.submitError.set(undefined);
    try {
      const { receiptCode } = await this.api.invoke(submitReport, {
        body: {
          whatHappened: this.whatHappened().trim(),
          whereAndWhen: this.whereAndWhen().trim() || null,
          reporterIdentity: this.reporterIdentity().trim() || null,
        },
      });
      this.receiptCode.set(receiptCode);
      for (const text of [this.whatHappened, this.whereAndWhen, this.reporterIdentity]) {
        text.set('');
      }
      this.focusHeading();
    } catch (error) {
      this.submitError.set(submitErrorMessage(error));
    } finally {
      this.sending.set(false);
    }
  }

  private errorWhenAttempted(check: () => string | undefined) {
    return computed(() => (this.attempted() ? check() : undefined));
  }

  /** Tells screen reader users that the content has changed. */
  private focusHeading(): void {
    afterNextRender(() => this.heading()?.nativeElement.focus(), { injector: this.injector });
  }
}
