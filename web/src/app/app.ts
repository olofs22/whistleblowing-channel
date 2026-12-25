import { ChangeDetectionStrategy, Component } from '@angular/core';
import { RouterLink, RouterOutlet } from '@angular/router';
import { LanguageSwitcher } from './shared/ui/language-switcher';

@Component({
  selector: 'app-root',
  imports: [LanguageSwitcher, RouterLink, RouterOutlet],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <header class="border-b border-neutral-100">
      <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-4 p-4">
        <a
          routerLink="/"
          class="py-1 font-semibold text-brand-700"
          i18n="Site name, links to the start page|@@app.name"
          >Whistleblowing channel</a
        >
        <ui-language-switcher />
      </div>
    </header>
    <main class="mx-auto max-w-3xl px-4 py-8">
      <router-outlet />
    </main>
  `,
})
export class App {}
