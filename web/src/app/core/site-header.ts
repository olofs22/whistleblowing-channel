import { ChangeDetectionStrategy, Component, LOCALE_ID, computed, inject } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { NavigationEnd, Router, RouterLink } from '@angular/router';
import { filter, map } from 'rxjs';
import { LanguageLink, LanguageSwitcher } from '../shared/ui/language-switcher';

const LOCALES = ['en', 'sv'];

/** Each language is named in that language, so that its speakers recognize it. */
function nativeName(locale: string): string {
  return new Intl.DisplayNames([locale], { type: 'language' }).of(locale) ?? locale;
}

@Component({
  selector: 'app-site-header',
  imports: [LanguageSwitcher, RouterLink],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <header class="bg-brand-400">
      <div
        class="relative z-10 [view-transition-name:site-header] mx-auto flex max-w-2xl flex-wrap items-center justify-between gap-x-6 gap-y-1 px-5 py-4"
      >
        <a
          routerLink="/"
          class="py-1 font-bold"
          i18n="Site name, links to the start page|@@app.name"
          >Whistleblowing channel</a
        >
        <ui-language-switcher [links]="languageLinks()" />
      </div>
    </header>
  `,
})
export class SiteHeader {
  private readonly router = inject(Router);
  private readonly activeLocale = inject(LOCALE_ID).split('-')[0];

  private readonly url = toSignal(
    this.router.events.pipe(
      filter((event) => event instanceof NavigationEnd),
      map((event) => event.urlAfterRedirects),
    ),
    { initialValue: this.router.url },
  );

  protected readonly languageLinks = computed<LanguageLink[]>(() =>
    LOCALES.map((locale) => ({
      locale,
      name: nativeName(locale),
      href: `/${locale}${this.url()}`,
      current: locale === this.activeLocale,
    })),
  );
}
