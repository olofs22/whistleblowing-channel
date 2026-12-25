import { Directive } from '@angular/core';

/** The main heading of a page. Can receive focus when the content changes. */
@Directive({
  selector: 'h1[uiTitle]',
  host: {
    tabindex: '-1',
    class: 'text-3xl leading-tight font-extrabold tracking-tight text-balance sm:text-4xl',
  },
})
export class Title {}
