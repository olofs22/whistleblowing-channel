import { Directive, computed, input } from '@angular/core';

const BASE =
  'inline-block cursor-pointer rounded-lg border-2 border-ink px-5 py-2.5 font-bold transition duration-150 enabled:hover:-translate-y-0.5 enabled:active:translate-y-0 [a]:hover:-translate-y-0.5 [a]:active:translate-y-0 disabled:cursor-default disabled:opacity-60';
const VARIANTS = {
  primary: `${BASE} bg-ink text-white shadow-button enabled:hover:bg-brand-700 [a]:hover:bg-brand-700`,
  secondary: `${BASE} text-ink enabled:hover:bg-brand-100 [a]:hover:bg-white`,
};

/** The look of a button, for `button` and for links that start something. */
@Directive({ selector: '[uiButton]', host: { '[class]': 'classes()' } })
export class Button {
  readonly variant = input<keyof typeof VARIANTS>('primary');
  protected readonly classes = computed(() => VARIANTS[this.variant()]);
}
