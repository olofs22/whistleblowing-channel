import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Button } from '../../shared/ui/button';

@Component({
  selector: 'app-receipt',
  imports: [Button, RouterLink],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <p class="mt-4" i18n="@@receipt.sent">Your report has been sent.</p>
    <p
      class="mt-6 rounded-lg bg-neutral-100 p-4 text-center font-mono text-2xl font-semibold wrap-break-word"
    >
      <span data-testid="receipt-code">{{ groupedCode() }}</span>
    </p>
    <p class="mt-4 font-semibold" i18n="@@receipt.warning">
      Save this code now. It is shown only once and cannot be recovered.
    </p>
    <p class="mt-2" i18n="@@receipt.usage">
      The code is the only way back to your case. Anyone who has it can read the case, so keep it
      private. In this demonstration you cannot follow the case yet.
    </p>
    <label class="mt-6 flex items-center gap-3 py-1">
      <input
        #saved
        type="checkbox"
        class="size-6 shrink-0"
        (change)="codeSaved.emit(saved.checked)"
      />
      <span i18n="@@receipt.saved">I have saved the code</span>
    </label>
    <a uiButton class="mt-6" routerLink="/" i18n="@@receipt.done">Go to the start page</a>
  `,
})
export class Receipt {
  readonly code = input.required<string>();
  readonly codeSaved = output<boolean>();

  /** Groups of four are easier to write down. */
  protected readonly groupedCode = computed(
    () =>
      this.code()
        .match(/.{1,4}/g)
        ?.join('-') ?? '',
  );
}
