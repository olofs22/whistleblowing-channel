import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { ReporterCase } from '../../api/models';

@Component({
  selector: 'app-case-view',
  imports: [DatePipe],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <dl class="mt-6 grid gap-4">
      <div>
        <dt class="font-semibold" i18n="@@case.received">We received your report</dt>
        <dd>{{ case().receivedOn | date: 'longDate' }}</dd>
      </div>
      <div>
        <dt class="font-semibold" i18n="@@case.acknowledgementDue">
          Last day for us to confirm that we have received it
        </dt>
        <dd>{{ case().acknowledgementDue | date: 'longDate' }}</dd>
      </div>
      <div>
        <dt class="font-semibold" i18n="@@case.feedbackDue">
          Last day for us to tell you what we have done
        </dt>
        <dd>{{ case().feedbackDue | date: 'longDate' }}</dd>
      </div>
    </dl>

    <h2 class="mt-8 text-xl font-semibold" i18n="@@case.messages">Messages</h2>
    @if (case().messages.length) {
      <ol class="mt-4 grid gap-4">
        @for (message of case().messages; track $index) {
          <li class="rounded-lg bg-neutral-100 p-4">
            <p>
              <span class="font-semibold">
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
  readonly case = input.required<ReporterCase>();
}
