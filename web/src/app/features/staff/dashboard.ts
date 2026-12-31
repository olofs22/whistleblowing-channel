import { DatePipe } from '@angular/common';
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
import { AssignedCase, StaffCase } from '../../api/models';
import { Button } from '../../shared/ui/button';
import { TextField } from '../../shared/ui/text-field';
import { lengthError } from '../../shared/length-error';

@Component({
  selector: 'app-dashboard',
  imports: [DatePipe, Button, TextField],
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { '(document:visibilitychange)': 'visibilityChanged()' },
  template: ` <div class="mt-8 border-t-2 border-brand-100 pt-6" [hidden]="hidden()">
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
        (click)="refresh()"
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
    @if (busy()) {
      <p role="status" class="mt-3" i18n="@@staff.wait">Please wait…</p>
    }
    @if (selected(); as item) {
      <h2 class="mt-6 text-2xl font-bold" tabindex="-1" #heading>
        <span i18n="@@desk.case">Case</span>
        <span class="ml-2 font-mono">{{ item.dates.id.slice(0, 8) }}</span>
      </h2>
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
            <dt i18n="@@desk.ack">Confirm receipt by</dt>
            <dd class="font-bold">{{ entry.acknowledgementDue | date: 'mediumDate' }}</dd>
          </div>
          <div>
            <dt i18n="@@desk.feedback">Give feedback by</dt>
            <dd class="font-bold">{{ entry.feedbackDue | date: 'mediumDate' }}</dd>
          </div>
        </dl>
      </section>
    } @empty {
      @if (!busy() && !error()) {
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
            <p class="mt-2 wrap-anywhere whitespace-pre-wrap">{{ message.text }}</p>
          </li>
        } @empty {
          <li class="mt-2" i18n="@@case.noMessages">There are no messages yet.</li>
        }
      </ol>
      <form class="mt-8" (submit)="$event.preventDefault(); send(item.dates.id)">
        <fieldset [disabled]="busy()">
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
  readonly sessionEnded = output<void>();
  readonly draft = signal('');
  protected readonly selected = signal<StaffCase | null>(null);
  protected readonly cases = signal<AssignedCase[]>([]);
  protected readonly error = signal('');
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
      afterNextRender(() => this.heading()?.nativeElement.focus(), { injector: this.injector });
  }

  protected visibilityChanged() {
    this.hidden.set(true);
    if (!document.hidden) void this.checkAccess();
  }

  private async checkAccess() {
    try {
      const current = await this.api.invoke(assignedCases);
      if (this.destroy.destroyed) return;
      this.cases.set(current);
      const active = this.selected();
      if (active && !current.some((row) => row.id === active.dates.id)) this.clear();
      if (!document.hidden) this.hidden.set(false);
    } catch (e) {
      if (!this.destroy.destroyed) this.failed(e);
    }
  }

  private clear() {
    this.selected.set(null);
    this.draft.set('');
    this.validation.set(undefined);
    this.notice.set('');
  }

  private failed(e: unknown) {
    if (e instanceof HttpErrorResponse && e.status === 401) {
      this.clear();
      this.sessionEnded.emit();
      return;
    }
    this.clear();
    this.cases.set([]);
    this.hidden.set(document.hidden);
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
      if (id) this.selected.set(await this.api.invoke(handlerCase, { body: { id } }));
      else await this.checkAccess();
    } catch (e) {
      this.failed(e);
    } finally {
      this.busy.set(false);
    }
  }

  protected async open(id: string) {
    this.busy.set(true);
    this.error.set('');
    try {
      this.selected.set(await this.api.invoke(handlerCase, { body: { id } }));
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
    this.validation.set(
      this.draft().trim()
        ? lengthError(this.draft(), 5000)
        : $localize`:@@desk.required:Write a reply first.`,
    );
    if (this.validation()) return;
    this.busy.set(true);
    try {
      await this.api.invoke(reply, { body: { id, text: this.draft() } });
      this.draft.set('');
      this.notice.set($localize`:@@desk.sent:Reply sent.`);
    } catch (e) {
      if (e instanceof HttpErrorResponse && [401, 404].includes(e.status)) this.failed(e);
      else
        this.notice.set(
          $localize`:@@desk.uncertain:Could not confirm delivery. Refresh the messages before trying again.`,
        );
      return;
    } finally {
      this.busy.set(false);
    }
    await this.refresh();
  }
}
