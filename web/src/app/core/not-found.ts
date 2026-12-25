import { ChangeDetectionStrategy, Component } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Page } from '../shared/ui/page';
import { Title } from '../shared/ui/title';
import { Whistle } from '../shared/ui/whistle';

@Component({
  selector: 'app-not-found',
  imports: [Page, RouterLink, Title, Whistle],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <ui-page>
      <ui-whistle class="mb-6 w-24" />
      <h1 uiTitle i18n="@@notFound.title">Page not found</h1>
      <p class="mt-4" i18n="@@notFound.description">
        The address may be wrong, or the page may have been removed.
      </p>
      <a
        routerLink="/"
        class="mt-4 inline-block py-1 text-brand-700 underline hover:text-ink"
        i18n="@@notFound.home"
        >Go to the start page</a
      >
    </ui-page>
  `,
})
export class NotFound {}
