import { ChangeDetectionStrategy, Component } from '@angular/core';
import { ServiceStatus } from './service-status';

@Component({
  selector: 'app-home',
  imports: [ServiceStatus],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <h1 class="text-3xl font-semibold" i18n="@@home.title">Report misconduct at work</h1>
    <p class="mt-4 text-lg" i18n="@@home.intro">
      This service will let you report misconduct and follow what happens to your report. You will
      not have to give your name.
    </p>
    <section
      aria-labelledby="demo-title"
      class="mt-8 rounded-lg bg-warning-100 p-4 text-warning-800"
    >
      <h2 id="demo-title" class="font-semibold" i18n="@@home.demoTitle">This is a demonstration</h2>
      <p class="mt-1" i18n="@@home.demoDescription">
        You cannot submit reports yet. The service has had no legal or security review and must not
        be used for real cases.
      </p>
    </section>
    <app-service-status class="mt-6 block" />
  `,
})
export class Home {}
