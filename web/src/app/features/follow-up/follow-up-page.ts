import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  Injector,
  afterNextRender,
  inject,
  signal,
  viewChild,
} from '@angular/core';
import { Api } from '../../api/api';
import { sendMessage, viewCase } from '../../api/functions';
import { ReporterCase } from '../../api/models';
import { UnsavedWork } from '../../core/unsaved-work.guard';
import { lengthError } from '../../shared/length-error';
import { Button } from '../../shared/ui/button';
import { Page } from '../../shared/ui/page';
import { TextField } from '../../shared/ui/text-field';
import { Title } from '../../shared/ui/title';
import { CaseView } from './case-view';
import { followUpErrorMessage } from './follow-up-errors';

/** The receipt code exists only in this component's memory, never in the URL or browser storage. */
@Component({
  selector: 'app-follow-up-page',
  imports: [Button, CaseView, Page, TextField, Title],
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { '(window:beforeunload)': 'warnBeforeUnload($event)' },
  template: `
    <ui-page>
      @if (openCase(); as case) {
        <h1 #heading uiTitle i18n="@@followUp.case.title">Your case</h1>
        <app-case-view [case]="case" />
        <form novalidate class="mt-10" (submit)="$event.preventDefault(); send()">
          <ui-text-field
            fieldId="message"
            label="Write a message to the case handler"
            i18n-label="@@followUp.message.label"
            hint="The message can reveal who you are. You cannot change it after you send it."
            i18n-hint="@@followUp.message.hint"
            [error]="messageError()"
            [(value)]="message"
          />
          <p role="status" class="mt-2">{{ sentNotice() }}</p>
          <div class="mt-4 flex flex-wrap gap-4">
            <button uiButton type="submit" [disabled]="busy()" i18n="@@followUp.message.send">
              Send the message
            </button>
            <button
              uiButton
              variant="secondary"
              type="button"
              [disabled]="busy()"
              (click)="close()"
              i18n="@@followUp.close"
            >
              Close the case
            </button>
          </div>
        </form>
      } @else {
        <h1 #heading uiTitle i18n="@@followUp.title">Follow your case</h1>
        <form novalidate (submit)="$event.preventDefault(); open()">
          <ui-text-field
            class="mt-8 block"
            fieldId="receipt-code"
            label="Receipt code"
            i18n-label="@@followUp.code.label"
            hint="The code of 20 characters that you got when you sent the report."
            i18n-hint="@@followUp.code.hint"
            [singleLine]="true"
            [error]="codeError()"
            [(value)]="code"
          />
          <button uiButton class="mt-8" type="submit" [disabled]="busy()" i18n="@@followUp.open">
            Open the case
          </button>
        </form>
      }
    </ui-page>
  `,
})
export class FollowUpPage implements UnsavedWork {
  private readonly api = inject(Api);
  private readonly injector = inject(Injector);
  private readonly heading = viewChild<ElementRef<HTMLElement>>('heading');

  protected readonly code = signal('');
  /** The code that opened the case. The field can change while the case is loading. */
  private caseCode = '';
  protected readonly codeError = signal<string | undefined>(undefined);
  protected readonly openCase = signal<ReporterCase | undefined>(undefined);
  protected readonly message = signal('');
  protected readonly messageError = signal<string | undefined>(undefined);
  protected readonly sentNotice = signal('');
  protected readonly busy = signal(false);

  hasUnsavedWork(): boolean {
    return this.message().trim() !== '';
  }

  protected warnBeforeUnload(event: BeforeUnloadEvent): void {
    if (this.hasUnsavedWork()) event.preventDefault();
  }

  protected async open(): Promise<void> {
    if (this.busy()) return;
    if (!this.code().trim()) {
      this.codeError.set($localize`:@@followUp.error.noCode:Enter your receipt code.`);
      return;
    }
    this.codeError.set(undefined);
    this.busy.set(true);
    try {
      const code = this.code();
      this.openCase.set(await this.load(code));
      this.caseCode = code;
      this.focusHeading();
    } catch (error) {
      this.codeError.set(followUpErrorMessage(error));
    } finally {
      this.busy.set(false);
    }
  }

  protected async send(): Promise<void> {
    if (this.busy()) return;
    this.sentNotice.set('');
    this.messageError.set(
      this.message().trim()
        ? lengthError(this.message(), 5_000)
        : $localize`:@@followUp.error.noMessage:Write a message first.`,
    );
    if (this.messageError()) return;

    this.busy.set(true);
    try {
      await this.api.invoke(sendMessage, {
        body: { receiptCode: this.caseCode, text: this.message() },
      });
      this.message.set('');
      this.sentNotice.set($localize`:@@followUp.message.sent:Your message has been sent.`);
      // The message is sent even if the case cannot be refreshed, so this must not look like a failure.
      this.openCase.set(await this.load(this.caseCode).catch(() => this.openCase()));
    } catch (error) {
      this.messageError.set(followUpErrorMessage(error));
    } finally {
      this.busy.set(false);
    }
  }

  /** Forgets the code, for shared computers. */
  protected close(): void {
    if (
      this.hasUnsavedWork() &&
      !window.confirm(
        $localize`:@@followUp.closeUnsent:You have not sent your message. Do you want to close the case anyway?`,
      )
    ) {
      return;
    }
    this.openCase.set(undefined);
    this.caseCode = '';
    this.code.set('');
    this.message.set('');
    this.messageError.set(undefined);
    this.sentNotice.set('');
    this.focusHeading();
  }

  private load(receiptCode: string): Promise<ReporterCase> {
    return this.api.invoke(viewCase, { body: { receiptCode } });
  }

  /** Tells screen reader users that the content has changed. */
  private focusHeading(): void {
    afterNextRender(() => this.heading()?.nativeElement.focus(), { injector: this.injector });
  }
}
