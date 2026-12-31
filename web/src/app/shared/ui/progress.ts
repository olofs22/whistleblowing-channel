import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

/** Lets the colored surface of the site header grow with every step. The step must also be given as text. */
@Component({
  selector: 'ui-progress',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { class: 'block h-4 bg-brand-100', 'aria-hidden': 'true' },
  template: `
    <div
      class="h-full bg-brand-400 transition-[width] duration-500 ease-out"
      [style.width.%]="percent()"
    ></div>
  `,
})
export class Progress {
  readonly value = input.required<number>();
  readonly max = input.required<number>();
  protected readonly percent = computed(() => (100 * this.value()) / this.max());
}
