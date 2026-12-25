import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

/** Lets the colored surface of the site header grow with every step. The step must also be given as text. */
@Component({
  selector: 'ui-progress',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { class: 'block h-5 bg-brand-100', 'aria-hidden': 'true' },
  template: `
    <div
      class="flex h-full justify-end rounded-r-full bg-brand-400 p-0.5 transition-[width] duration-500 ease-out"
      [style.width.%]="percent()"
    >
      <!-- The ball from the whistle rolls along. -->
      <div class="aspect-square h-full rounded-full border-2 border-ink bg-sun-300"></div>
    </div>
  `,
})
export class Progress {
  readonly value = input.required<number>();
  readonly max = input.required<number>();
  protected readonly percent = computed(() => (100 * this.value()) / this.max());
}
