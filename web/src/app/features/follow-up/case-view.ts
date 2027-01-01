import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { ReporterCase } from '../../api/models';

@Component({
  selector: 'app-case-view',
  imports: [DatePipe],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <dl class="mt-8">
      <div [class]="milestone + ' before:bg-ink'">
        <dt class="font-bold" i18n="@@case.received">We received your report</dt>
        <dd>{{ case().receivedOn | date: 'longDate' }}</dd>
      </div>
      @let acknowledgement = case().deadlines.acknowledgement;
      <div [class]="milestone + (acknowledgement.doneOn ? ' before:bg-ink' : ' before:bg-white')">
        @if (acknowledgement.doneOn) {
          <dt class="font-bold" i18n="@@case.acknowledged">
            We confirmed that we have received it
          </dt>
        } @else {
          <dt class="font-bold" i18n="@@case.acknowledgementDue">
            Last day for us to confirm that we have received it
          </dt>
        }
        <dd>{{ acknowledgement.doneOn ?? acknowledgement.due | date: 'longDate' }}</dd>
      </div>
      @let feedback = case().deadlines.feedback;
      <div [class]="milestone + (feedback.doneOn ? ' before:bg-ink' : ' before:bg-white')">
        @if (feedback.doneOn) {
          <dt class="font-bold" i18n="@@case.feedbackGiven">We told you what we have done</dt>
        } @else {
          <dt class="font-bold" i18n="@@case.feedbackDue">
            Last day for us to tell you what we have done
          </dt>
        }
        <dd>{{ feedback.doneOn ?? feedback.due | date: 'longDate' }}</dd>
      </div>
    </dl>

    <h2 class="mt-10 text-2xl font-extrabold tracking-tight" i18n="@@case.messages">Messages</h2>
    @if (case().messages.length) {
      <ol class="mt-4 grid gap-4">
        @for (message of case().messages; track $index) {
          <li
            class="animate-arrive rounded-3xl border-2 px-5 py-4"
            [class]="
              message.author === 'reporter'
                ? 'ml-6 rounded-br-sm border-brand-100 bg-brand-100 sm:ml-16'
                : 'mr-6 rounded-bl-sm border-ink-soft sm:mr-16'
            "
          >
            <p class="text-base">
              <span class="font-bold">
                @if (message.author === 'reporter') {
                  <ng-container i18n="Sender of a message|@@case.fromYou">You</ng-container>
                } @else {
                  <ng-container i18n="Sender of a message|@@case.fromCaseHandler"
                    >Case handler</ng-container
                  >
                }
              </span>
              {{ message.sentOn | date: 'longDate' }}
            </p>
            @switch (message.kind) {
              @case ('acknowledgement') {
                <p class="font-bold" i18n="@@kind.acknowledgement">Confirmation of receipt</p>
              }
              @case ('feedback') {
                <p class="font-bold" i18n="@@kind.feedback">Feedback</p>
              }
            }
            <p class="mt-1 wrap-break-word whitespace-pre-wrap">{{ message.text }}</p>
          </li>
        }
      </ol>
    } @else {
      <p class="mt-2" i18n="@@case.noMessages">There are no messages yet.</p>
    }
  `,
})
export class CaseView {
  /** A point on a line through the dates. Filled when it has happened. */
  protected readonly milestone =
    'relative border-l-4 border-brand-400 pb-6 pl-6 last:pb-0 before:absolute before:top-1.5 before:-left-2.5 before:size-4 before:rounded-full before:border-2 before:border-ink';

  readonly case = input.required<ReporterCase>();
}
