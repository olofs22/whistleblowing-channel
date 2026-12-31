import { Directive, computed, input } from '@angular/core';

const BASE =
  'inline-block cursor-pointer rounded-full border-2 border-ink px-6 py-2.5 font-bold transition duration-150 motion-safe:enabled:hover:-translate-y-0.5 motion-safe:enabled:active:translate-y-0 motion-safe:enabled:active:scale-95 motion-safe:[a]:hover:-translate-y-0.5 motion-safe:[a]:active:translate-y-0 motion-safe:[a]:active:scale-95 disabled:cursor-default disabled:opacity-60';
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
