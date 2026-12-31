import { ChangeDetectionStrategy, Component } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Button } from '../../shared/ui/button';
import { Page } from '../../shared/ui/page';
import { ServiceStatus } from './service-status';
import { SoundRings } from './sound-rings';

@Component({
  selector: 'app-home',
  imports: [Button, Page, RouterLink, ServiceStatus, SoundRings],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="relative bg-brand-400 shadow-below [view-transition-name:hero]">
      <!-- Reaches up behind the content of the site header. -->
      <app-sound-rings class="inset-x-0 -top-28 bottom-0" />
      <div class="relative mx-auto max-w-2xl px-5 pt-10 pb-14 sm:pt-16 sm:pb-20">
        <h1
          class="animate-rise text-4xl leading-[1.05] font-bold tracking-tight text-balance sm:text-6xl"
          i18n="@@home.title"
        >
          Report misconduct at work
        </h1>
        <p class="mt-6 animate-rise text-xl [--delay:80ms]" i18n="@@home.intro">
          Tell us what happened, step by step. You do not have to give your name. When you have sent
          the report, you get a receipt code for your case.
        </p>
        <section
          aria-labelledby="demo-title"
          class="mt-8 animate-rise rounded-lg border-2 border-warning-800 bg-warning-100 p-5 shadow-lifted [--delay:160ms]"
        >
          <h2 id="demo-title" class="font-bold text-warning-800" i18n="@@home.demoTitle">
            This is a demonstration
          </h2>
          <p class="mt-1 text-base" i18n="@@home.demoDescription">
            Do not enter real information. No one reads or answers the reports. The service has had
            no legal or security review and must not be used for real cases.
          </p>
        </section>
        <div class="mt-8 flex animate-rise flex-wrap gap-4 [--delay:240ms]">
          <a uiButton routerLink="/report" i18n="@@home.start">Start a report</a>
          <a uiButton variant="secondary" routerLink="/follow-up" i18n="@@home.followUp"
            >Follow your case</a
          >
        </div>
      </div>
    </div>
    <ui-page>
      <h2 class="text-2xl font-bold tracking-tight" i18n="@@home.privacyTitle">Before you start</h2>
      <p class="mt-3" i18n="@@home.privacy">
        We do not store your IP address. Your employer's network may still show that you visited
        this site. Use a private device and network if this worries you.
      </p>
      <p class="mt-3" i18n="@@home.language">
        Choose a language first. If you switch later, the text you have written is lost.
      </p>
      <app-service-status class="mt-8 block text-base" />
    </ui-page>
  `,
})
export class Home {}
