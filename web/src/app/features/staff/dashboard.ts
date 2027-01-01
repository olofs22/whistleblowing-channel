import { DatePipe, NgTemplateOutlet } from '@angular/common';
import { HttpErrorResponse } from '@angular/common/http';
import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  ElementRef,
  Injector,
  afterNextRender,
  inject,
  output,
  signal,
  viewChild,
} from '@angular/core';
import { Api } from '../../api/api';
import { assignedCases, handlerCase, reply } from '../../api/functions';
import { AssignedCase, MessageKind, StaffCase } from '../../api/models';
import { Button } from '../../shared/ui/button';
import { TextField } from '../../shared/ui/text-field';
import { lengthError } from '../../shared/length-error';

@Component({
  selector: 'app-dashboard',
  imports: [DatePipe, NgTemplateOutlet, Button, TextField],
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { '(document:visibilitychange)': 'visibilityChanged()' },
  template: ` @if (unchecked()) {
      <div
        class="mt-8 rounded-lg border-2 border-danger-800 bg-danger-100 p-4 text-danger-800"
        role="alert"
      >
        <p i18n="@@desk.unchecked">Could not check your access, so your cases are hidden.</p>
        @if (draft()) {
          <p class="mt-2" i18n="@@desk.draftKept">
            Your unsent reply is kept until your access can be checked.
          </p>
        }
        <button
          #retryButton
          class="mt-2 cursor-pointer font-bold underline underline-offset-4"
          (click)="retry()"
          i18n="@@desk.retry"
        >
          Try again
        </button>
      </div>
    } @else if (busy() || hidden()) {
      <p role="status" class="mt-3" i18n="@@staff.wait">Please wait…</p>
    }
    <div class="mt-8 border-t-2 border-brand-100 pt-6" [hidden]="hidden()">
      <div class="flex flex-wrap items-center justify-between gap-3">
        @if (selected(); as item) {
          <button
            uiButton
            variant="secondary"
            [disabled]="busy()"
            (click)="back()"
            i18n="@@desk.back"
          >
            All assigned cases
          </button>
        } @else {
          <h2 class="text-2xl font-bold" tabindex="-1" #heading i18n="@@desk.assigned">
            Assigned cases
          </h2>
        }
        <button
          class="cursor-pointer font-bold text-brand-700 underline underline-offset-4"
          [disabled]="busy()"
          (click)="notice.set(''); refresh()"
          i18n="@@desk.refresh"
        >
          Refresh
        </button>
      </div>
      @if (error()) {
        <p
          class="mt-4 rounded-lg border-2 border-danger-800 bg-danger-100 p-4 text-danger-800"
          role="alert"
        >
          {{ error() }}
        </p>
      }
      @if (selected(); as item) {
        <h2 class="mt-6 text-2xl font-bold" tabindex="-1" #heading>
          <span i18n="@@desk.case">Case</span>
          <span class="ml-2 font-mono">{{ item.dates.id.slice(0, 8) }}</span>
        </h2>
      }
      @if (!selected() && damaged().length) {
        <div class="mt-4 rounded-lg border-2 border-danger-800 bg-danger-100 p-4 text-danger-800">
          <p i18n="@@desk.damaged">
            These cases are assigned to you but cannot be opened, because their stored data is
            damaged. Their deadlines still apply. Contact the person who runs the service.
          </p>
          <ul class="mt-2 font-mono">
            @for (id of damaged(); track id) {
              <li>{{ id.slice(0, 8) }}</li>
            }
          </ul>
        </div>
      }
      @for (entry of selected() ? [selected()!.dates] : cases(); track entry.id) {
        <section class="mt-5 rounded-2xl border-2 border-brand-100 p-5">
          @if (!selected()) {
            <h3>
              <button
                class="cursor-pointer text-xl font-bold text-brand-700 underline underline-offset-4"
                [disabled]="busy()"
                (click)="open(entry.id)"
              >
                <span i18n="@@desk.open">Open case</span>
                <span class="ml-2 font-mono">{{ entry.id.slice(0, 8) }}</span>
              </button>
            </h3>
          }
          <dl class="grid gap-3 text-base sm:grid-cols-3" [class.mt-4]="!selected()">
            <div>
              <dt i18n="@@desk.received">Received</dt>
              <dd class="font-bold">{{ entry.receivedOn | date: 'mediumDate' }}</dd>
            </div>
            <div>
              @if (entry.deadlines.acknowledgement.doneOn) {
                <dt i18n="@@desk.acknowledged">Receipt confirmed</dt>
              } @else {
                <dt i18n="@@desk.ack">Confirm receipt by</dt>
              }
              <ng-container
                *ngTemplateOutlet="day; context: { $implicit: entry.deadlines.acknowledgement }"
              />
            </div>
            <div>
              @if (entry.deadlines.feedback.doneOn) {
                <dt i18n="@@desk.feedbackGiven">Feedback given</dt>
              } @else {
                <dt i18n="@@desk.feedback">Give feedback by</dt>
              }
              <ng-container
                *ngTemplateOutlet="day; context: { $implicit: entry.deadlines.feedback }"
              />
            </div>
          </dl>
          <ng-template #day let-deadline>
            <dd class="font-bold">
              {{ deadline.doneOn ?? deadline.due | date: 'mediumDate' }}
              @switch (deadline.status) {
                @case ('overdue') {
                  <span class="block text-danger-800" i18n="@@desk.overdue">Overdue</span>
                }
                @case ('met_late') {
                  <span class="block" i18n="@@desk.late">Done late</span>
                }
              }
            </dd>
          </ng-template>
        </section>
      } @empty {
        @if (!busy() && !error() && !damaged().length) {
          <p class="mt-5 rounded-2xl bg-brand-100 p-5" i18n="@@desk.empty">
            No cases are assigned to you.
          </p>
        }
      }
      @if (selected(); as item) {
        <h3 class="mt-8 text-xl font-bold" i18n="@@desk.report">Report</h3>
        <p class="mt-2 wrap-anywhere whitespace-pre-wrap">{{ item.whatHappened }}</p>
        @if (item.whereAndWhen) {
          <h3 class="mt-6 font-bold" i18n="@@desk.where">Where and when</h3>
          <p class="wrap-anywhere whitespace-pre-wrap">{{ item.whereAndWhen }}</p>
        }
        @if (item.reporterIdentity) {
          <h3 class="mt-6 font-bold" i18n="@@desk.identity">Reporter details</h3>
          <p class="wrap-anywhere whitespace-pre-wrap">{{ item.reporterIdentity }}</p>
        }
        <h3 class="mt-8 text-xl font-bold" i18n="@@case.messages">Messages</h3>
        <ol>
          @for (message of item.messages; track $index) {
            <li
              class="mt-4 rounded-2xl border-2 border-brand-100 p-4"
              [class.bg-brand-100]="message.author === 'case_handler'"
            >
              <div class="flex flex-wrap justify-between gap-2 text-base">
                @if (message.author === 'reporter') {
                  <strong i18n="@@desk.reporter">Reporter</strong>
                } @else {
                  <strong i18n="@@desk.handler">Case handler</strong>
                }
                <span>{{ message.sentOn | date: 'longDate' }}</span>
              </div>
              @switch (message.kind) {
                @case ('acknowledgement') {
                  <p class="font-bold" i18n="@@kind.acknowledgement">Confirmation of receipt</p>
                }
                @case ('feedback') {
                  <p class="font-bold" i18n="@@kind.feedback">Feedback</p>
                }
              }
              <p class="mt-2 wrap-anywhere whitespace-pre-wrap">{{ message.text }}</p>
            </li>
          } @empty {
            <li class="mt-2" i18n="@@case.noMessages">There are no messages yet.</li>
          }
        </ol>
        <form class="mt-8" (submit)="$event.preventDefault(); send(item.dates.id)">
          <fieldset [disabled]="busy()">
            <fieldset class="mb-6">
              <legend class="font-bold" i18n="@@desk.kind">What are you sending?</legend>
              <label class="mt-2 flex items-center gap-3">
                <input
                  type="radio"
                  name="kind"
                  class="size-5 shrink-0 accent-ink"
                  [checked]="kind() === 'message'"
                  (change)="choose('message')"
                />
                <span i18n="@@desk.kindMessage">A message</span>
              </label>
              @if (!item.dates.deadlines.acknowledgement.doneOn) {
                <label class="mt-2 flex items-center gap-3">
                  <input
                    type="radio"
                    name="kind"
                    class="size-5 shrink-0 accent-ink"
                    [checked]="kind() === 'acknowledgement'"
                    (change)="choose('acknowledgement')"
                  />
                  <span i18n="@@desk.kindAcknowledgement"
                    >Confirmation that the report has been received</span
                  >
                </label>
              }
              <label class="mt-2 flex items-center gap-3">
                <input
                  type="radio"
                  name="kind"
                  class="size-5 shrink-0 accent-ink"
                  [checked]="kind() === 'feedback'"
                  (change)="choose('feedback')"
                />
                <span i18n="@@desk.kindFeedback">Feedback on what has been done and why</span>
              </label>
            </fieldset>
            <ui-text-field
              fieldId="reply"
              label="Reply to the reporter"
              i18n-label="@@desk.write"
              hint="The reporter can read this message. You cannot edit it after sending."
              i18n-hint="@@desk.hint"
              [(value)]="draft"
              [error]="validation()"
            />
            <p role="status" class="mt-2 font-bold">{{ notice() }}</p>
            <button uiButton type="submit" class="mt-3" i18n="@@desk.send">Send reply</button>
          </fieldset>
        </form>
      }
    </div>`,
})
export class Dashboard {
  private readonly api = inject(Api);
  private readonly injector = inject(Injector);
  private readonly destroy = inject(DestroyRef);
  private readonly heading = viewChild<ElementRef<HTMLElement>>('heading');
  private readonly retryButton = viewChild<ElementRef<HTMLElement>>('retryButton');
  // An answer counts unless a newer check has been answered, or the tab has been hidden or shown since it was sent.
  // A newer check that still waits does not count, because then a server that hangs would never hide anything.
  private sentChecks = 0;
  private answeredCheck = 0;
  private firstValidCheck = 0;
  readonly sessionEnded = output<void>();
  readonly draft = signal('');
  private readonly acknowledgementText = $localize`:@@desk.acknowledgementText:We have received your report. You can follow the case and write to us with your receipt code.`;
  private readonly sentText = $localize`:@@desk.sent:Reply sent.`;
  protected readonly kind = signal<MessageKind>('message');
  protected readonly selected = signal<StaffCase | null>(null);
  protected readonly cases = signal<AssignedCase[]>([]);
  protected readonly damaged = signal<string[]>([]);
  /** A case could not be loaded. A successful access check does not clear it. */
  protected readonly error = signal('');
  /** The access is unknown, not denied. Everything is hidden, but kept until the next check. */
  protected readonly unchecked = signal(false);
  protected readonly validation = signal<string | undefined>(undefined);
  protected readonly notice = signal('');
  protected readonly busy = signal(false);
  protected readonly hidden = signal(false);

  constructor() {
    void this.refresh();
    const timer = window.setInterval(() => {
      if (!document.hidden && !this.busy()) void this.checkAccess();
    }, 30000);
    this.destroy.onDestroy(() => window.clearInterval(timer));
  }

  private focus() {
    if (!this.destroy.destroyed)
      afterNextRender(() => (this.retryButton() ?? this.heading())?.nativeElement.focus(), {
        injector: this.injector,
      });
  }

  protected visibilityChanged() {
    this.hidden.set(true);
    this.firstValidCheck = this.sentChecks + 1;
    if (!document.hidden) void this.checkAccess();
  }

  /** Returns false when a newer answer has already decided what is shown. */
  private async checkAccess(): Promise<boolean> {
    const check = ++this.sentChecks;
    const outdated = () => check < this.firstValidCheck || check < this.answeredCheck;
    try {
      const current = await this.api.invoke(assignedCases);
      if (this.destroy.destroyed || outdated()) return false;
      this.answeredCheck = check;
      this.cases.set(current.cases);
      this.damaged.set(current.damaged);
      const active = this.selected();
      if (active && !current.cases.some((row) => row.id === active.dates.id)) this.clear();
      this.unchecked.set(false);
      if (!document.hidden) this.hidden.set(false);
    } catch (e) {
      if (this.destroy.destroyed) return false;
      if (e instanceof HttpErrorResponse && e.status === 401) this.failed(e);
      else if (outdated()) return false;
      else {
        this.answeredCheck = check;
        this.hidden.set(true);
        this.unchecked.set(true);
      }
    }
    return true;
  }

  protected async retry() {
    // Removes the message, so that a new failure is announced again.
    this.unchecked.set(false);
    // A late answer must not reload the case or move focus while someone writes.
    if (!(await this.checkAccess())) {
      // The button that was clicked is gone, so the focus may have nowhere to be.
      if (document.activeElement === document.body) this.focus();
      return;
    }
    if (!this.hidden() && this.selected()) await this.refresh();
    this.focus();
  }

  private show(item: StaffCase) {
    this.selected.set(item);
    // Someone may have acknowledged the case since the kind was chosen.
    if (this.kind() === 'acknowledgement' && item.dates.deadlines.acknowledgement.doneOn)
      this.choose('message');
  }

  protected choose(kind: MessageKind) {
    // A warning about an uncertain delivery stays until the messages have been read again.
    if (this.notice() === this.sentText) this.notice.set('');
    this.kind.set(kind);
    if (kind === 'acknowledgement') {
      if (!this.draft().trim()) this.draft.set(this.acknowledgementText);
    } else if (this.draft() === this.acknowledgementText) this.draft.set('');
  }

  private clear() {
    this.selected.set(null);
    this.draft.set('');
    this.kind.set('message');
    this.validation.set(undefined);
    this.notice.set('');
    this.error.set('');
  }

  private failed(e: unknown) {
    if (e instanceof HttpErrorResponse && e.status === 401) {
      this.clear();
      this.sessionEnded.emit();
      return;
    }
    if (!(e instanceof HttpErrorResponse && e.status === 404)) {
      this.error.set(
        $localize`:@@desk.stale:Could not load the case. What you see may be out of date.`,
      );
      return;
    }
    this.clear();
    this.cases.set([]);
    this.error.set(
      $localize`:@@desk.unavailable:Could not load your cases. Check your access and refresh.`,
    );
  }

  protected async refresh() {
    if (this.busy()) return;
    this.busy.set(true);
    this.error.set('');
    try {
      const id = this.selected()?.dates.id;
      if (id) {
        const item = await this.api.invoke(handlerCase, { body: { id } });
        // A check may have closed the case in the meantime.
        if (this.selected()?.dates.id === id) this.show(item);
      } else await this.checkAccess();
    } catch (e) {
      this.failed(e);
    } finally {
      this.busy.set(false);
    }
  }

  protected async open(id: string) {
    this.busy.set(true);
    this.error.set('');
    this.notice.set('');
    try {
      const item = await this.api.invoke(handlerCase, { body: { id } });
      // A check may have removed the case from the list in the meantime.
      if (!this.cases().some((row) => row.id === id)) return;
      this.selected.set(item);
      this.focus();
    } catch (e) {
      this.failed(e);
    } finally {
      this.busy.set(false);
    }
  }

  protected back() {
    if (this.draft() && !window.confirm($localize`:@@desk.discard:Discard the unsent reply?`))
      return;
    this.clear();
    void this.refresh();
    this.focus();
  }

  protected async send(id: string) {
    if (this.busy()) return;
    this.notice.set('');
    const text = this.draft().trim();
    this.validation.set(
      text ? lengthError(text, 5000) : $localize`:@@desk.required:Write a reply first.`,
    );
    if (this.validation()) return;
    const kind = this.kind();
    if (!this.confirmed(kind)) return;
    this.busy.set(true);
    try {
      await this.api.invoke(reply, { body: { id, kind, text } });
      // A check may have closed the case in the meantime.
      if (this.selected()?.dates.id !== id) return;
      this.draft.set('');
      this.kind.set('message');
      this.notice.set(this.sentText);
    } catch (e) {
      const status = e instanceof HttpErrorResponse ? e.status : 0;
      if (status !== 409) {
        if ([401, 404].includes(status)) this.failed(e);
        else
          this.notice.set(
            $localize`:@@desk.uncertain:Could not confirm delivery. Refresh the messages before trying again.`,
          );
        return;
      }
      if (this.selected()?.dates.id !== id) return;
      this.choose('message');
      this.notice.set(
        $localize`:@@desk.alreadyAcknowledged:Receipt has already been confirmed. Read the messages before you send again.`,
      );
    } finally {
      this.busy.set(false);
    }
    await this.refresh();
  }

  /** These can meet a deadline and cannot be withdrawn (ADR 0012). */
  private confirmed(kind: MessageKind): boolean {
    switch (kind) {
      case 'message':
        return true;
      case 'acknowledgement':
        return window.confirm(
          $localize`:@@desk.confirmAcknowledgement:Send this to confirm that the report has been received? You cannot change or withdraw it.`,
        );
      case 'feedback':
        return window.confirm(
          $localize`:@@desk.confirmFeedback:Send this as feedback? The case will show that feedback has been given, and you cannot change or withdraw it.`,
        );
    }
  }
}
