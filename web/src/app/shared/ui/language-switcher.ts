import { ChangeDetectionStrategy, Component, LOCALE_ID, inject } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { NavigationEnd, Router } from '@angular/router';
import { filter, map } from 'rxjs';

const LOCALES = ['en', 'sv'];

/** Each language is named in that language, so that its speakers recognize it. */
function nativeName(locale: string): string {
  return new Intl.DisplayNames([locale], { type: 'language' }).of(locale) ?? locale;
}

/** Links to the same page in the other language builds. Following a link reloads the page. */
@Component({
  selector: 'ui-language-switcher',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <nav aria-label="Language" i18n-aria-label="@@languageSwitcher.label">
      <ul class="flex gap-4">
        @for (language of languages; track language.locale) {
          <li>
            <a
              class="inline-block py-1 capitalize underline-offset-4 aria-[current=true]:font-semibold not-aria-[current=true]:underline"
              [href]="'/' + language.locale + url()"
              [attr.lang]="language.locale"
              [attr.hreflang]="language.locale"
              [attr.aria-current]="language.current ? 'true' : null"
              >{{ language.name }}</a
            >
          </li>
        }
      </ul>
    </nav>
  `,
})
export class LanguageSwitcher {
  private readonly router = inject(Router);
  private readonly activeLocale = inject(LOCALE_ID).split('-')[0];

  protected readonly languages = LOCALES.map((locale) => ({
    locale,
    name: nativeName(locale),
    current: locale === this.activeLocale,
  }));

  protected readonly url = toSignal(
    this.router.events.pipe(
      filter((event) => event instanceof NavigationEnd),
      map((event) => event.urlAfterRedirects),
    ),
    { initialValue: this.router.url },
  );
}
