import { ChangeDetectionStrategy, Component } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { SiteHeader } from './core/site-header';

@Component({
  selector: 'app-root',
  imports: [RouterOutlet, SiteHeader],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <app-site-header />
    <main class="mx-auto max-w-3xl px-4 py-8">
      <router-outlet />
    </main>
  `,
})
export class App {}
