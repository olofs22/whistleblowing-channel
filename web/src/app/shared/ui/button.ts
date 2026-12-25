import { Directive, computed, input } from '@angular/core';

const BASE =
  'inline-block cursor-pointer rounded-md px-4 py-2 font-semibold disabled:cursor-default disabled:opacity-60';
const VARIANTS = {
  primary: `${BASE} bg-brand-600 text-white hover:bg-brand-700`,
  secondary: `${BASE} border border-brand-600 text-brand-600 hover:bg-neutral-100`,
};

/** The look of a button, for `button` and for links that start something. */
@Directive({ selector: '[uiButton]', host: { '[class]': 'classes()' } })
export class Button {
  readonly variant = input<keyof typeof VARIANTS>('primary');
  protected readonly classes = computed(() => VARIANTS[this.variant()]);
}
