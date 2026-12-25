import { ChangeDetectionStrategy, Component } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Button } from '../../shared/ui/button';
import { Page } from '../../shared/ui/page';
import { Whistle } from '../../shared/ui/whistle';
import { ServiceStatus } from './service-status';
import { SoundRings } from './sound-rings';

@Component({
  selector: 'app-home',
  imports: [Button, Page, RouterLink, ServiceStatus, SoundRings, Whistle],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="relative bg-brand-400 [view-transition-name:hero]">
      <!-- Reaches up behind the content of the site header. -->
      <app-sound-rings class="inset-x-0 -top-28 bottom-0" />
      <div class="relative mx-auto max-w-2xl px-5 pt-8 pb-18 sm:pt-16 sm:pb-22">
        <ui-whistle class="mb-5 w-20 -rotate-6 lg:hidden" />
        <h1
          class="animate-rise text-4xl leading-[1.05] font-extrabold tracking-tight text-balance max-[24rem]:text-3xl sm:text-6xl"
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
          class="mt-8 -rotate-1 animate-rise rounded-3xl border-2 border-warning-800 bg-warning-100 p-5 shadow-lifted sm:px-7 [--delay:160ms]"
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
      <svg
        aria-hidden="true"
        viewBox="0 0 1200 32"
        preserveAspectRatio="none"
        class="absolute inset-x-0 -bottom-px h-8 w-full fill-white"
      >
        <path d="M0 32h1200V14c-150 24-300 24-450 6S450-4 300 14 90 34 0 20Z" />
      </svg>
    </div>
    <ui-page>
      <h2 class="text-2xl font-extrabold tracking-tight" i18n="@@home.privacyTitle">
        Before you start
      </h2>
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
