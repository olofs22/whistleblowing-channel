import { ChangeDetectionStrategy, Component, input } from '@angular/core';

export interface LanguageLink {
  readonly locale: string;
  readonly name: string;
  readonly href: string;
  readonly current: boolean;
}

/** Links to other language builds. Following a link reloads the page. */
@Component({
  selector: 'ui-language-switcher',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <nav aria-label="Language" i18n-aria-label="@@languageSwitcher.label">
      <ul class="flex gap-4 text-base">
        @for (link of links(); track link.locale) {
          <li>
            <a
              class="inline-block py-1 capitalize underline-offset-4 aria-[current=true]:font-bold not-aria-[current=true]:underline"
              [href]="link.href"
              [attr.lang]="link.locale"
              [attr.hreflang]="link.locale"
              [attr.aria-current]="link.current ? 'true' : null"
              >{{ link.name }}</a
            >
          </li>
        }
      </ul>
    </nav>
  `,
})
export class LanguageSwitcher {
  readonly links = input.required<readonly LanguageLink[]>();
}
