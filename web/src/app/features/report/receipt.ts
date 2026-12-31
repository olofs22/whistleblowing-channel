import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Button } from '../../shared/ui/button';

@Component({
  selector: 'app-receipt',
  imports: [Button, RouterLink],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <p class="mt-4" i18n="@@receipt.sent">Your report has been sent.</p>
    <!-- Looks like a ticket, with a notch on each side. -->
    <p
      class="relative mt-6 animate-arrive rounded-3xl bg-brand-400 px-8 py-10 before:absolute before:top-1/2 before:-left-4 before:size-8 before:-translate-y-1/2 before:rounded-full before:bg-white after:absolute after:top-1/2 after:-right-4 after:size-8 after:-translate-y-1/2 after:rounded-full after:bg-white text-center font-mono text-2xl leading-relaxed font-bold wrap-break-word sm:text-3xl"
    >
      <span data-testid="receipt-code">{{ groupedCode() }}</span>
    </p>
    <p class="mt-6 font-bold" i18n="@@receipt.warning">
      Save this code now. It is shown only once and cannot be recovered.
    </p>
    <p class="mt-2" i18n="@@receipt.usage">
      The code is the only way back to your case. Anyone who has it can read the messages in the
      case, so keep it private.
    </p>
    <label class="mt-6 flex items-center gap-3 py-1">
      <input
        #saved
        type="checkbox"
        class="size-6 shrink-0 accent-ink"
        (change)="codeSaved.emit(saved.checked)"
      />
      <span i18n="@@receipt.saved">I have saved the code</span>
    </label>
    <a uiButton class="mt-8" routerLink="/" i18n="@@receipt.done">Go to the start page</a>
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
