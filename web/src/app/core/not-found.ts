import { ChangeDetectionStrategy, Component } from '@angular/core';
import { RouterLink } from '@angular/router';

@Component({
  selector: 'app-not-found',
  imports: [RouterLink],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <h1 class="text-3xl font-semibold" i18n="@@notFound.title">Page not found</h1>
    <p class="mt-4" i18n="@@notFound.description">
      The address may be wrong, or the page may have been removed.
    </p>
    <a
      routerLink="/"
      class="mt-4 inline-block py-1 text-brand-600 underline hover:text-brand-700"
      i18n="@@notFound.home"
      >Go to the start page</a
    >
  `,
})
export class NotFound {}
