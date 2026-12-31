import { ChangeDetectionStrategy, Component } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Button } from '../../shared/ui/button';
import { ServiceStatus } from './service-status';

@Component({
  selector: 'app-home',
  imports: [Button, RouterLink, ServiceStatus],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <h1 class="text-3xl font-semibold" i18n="@@home.title">Report misconduct at work</h1>
    <section
      aria-labelledby="demo-title"
      class="mt-6 rounded-lg bg-warning-100 p-4 text-warning-800"
    >
      <h2 id="demo-title" class="font-semibold" i18n="@@home.demoTitle">This is a demonstration</h2>
      <p class="mt-1" i18n="@@home.demoDescription">
        Do not enter real information. No one reads or answers the reports. The service has had no
        legal or security review and must not be used for real cases.
      </p>
    </section>
    <p class="mt-6 text-lg" i18n="@@home.intro">
      Tell us what happened, step by step. You do not have to give your name. When you have sent the
      report, you get a receipt code for your case.
    </p>
    <h2 class="mt-6 text-xl font-semibold" i18n="@@home.privacyTitle">Before you start</h2>
    <p class="mt-2" i18n="@@home.privacy">
      We do not store your IP address. Your employer's network may still show that you visited this
      site. Use a private device and network if this worries you.
    </p>
    <p class="mt-2" i18n="@@home.language">
      Choose a language first. If you switch later, the text you have written is lost.
    </p>
    <div class="mt-6 flex flex-wrap gap-4">
      <a uiButton routerLink="/report" i18n="@@home.start">Start a report</a>
      <a uiButton variant="secondary" routerLink="/follow-up" i18n="@@home.followUp"
        >Follow your case</a
      >
    </div>
    <app-service-status class="mt-6 block" />
  `,
})
export class Home {}
