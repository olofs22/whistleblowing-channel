import { ChangeDetectionStrategy, Component } from '@angular/core';

/** The readable column that holds the content of a page. */
@Component({
  selector: 'ui-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { class: 'mx-auto block max-w-2xl px-5 pt-10 pb-20' },
  template: `<ng-content />`,
})
export class Page {}
