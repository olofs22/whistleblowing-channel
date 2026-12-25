import { ChangeDetectionStrategy, Component, inject, resource } from '@angular/core';
import { Api } from '../../api/api';
import { getReadiness } from '../../api/functions';

@Component({
  selector: 'app-service-status',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <p role="status" class="flex items-center gap-2">
      @switch (readiness.status()) {
        @case ('resolved') {
          <svg aria-hidden="true" viewBox="0 0 16 16" class="size-4 shrink-0">
            <path d="m2 8 4 4 8-8" fill="none" stroke="currentColor" stroke-width="2" />
          </svg>
          <span i18n="@@serviceStatus.ok">The service is working.</span>
        }
        @case ('error') {
          <svg aria-hidden="true" viewBox="0 0 16 16" class="size-4 shrink-0 text-danger-800">
            <path d="m3 3 10 10M13 3 3 13" fill="none" stroke="currentColor" stroke-width="2" />
          </svg>
          <span class="text-danger-800" i18n="@@serviceStatus.unavailable"
            >The service is not available right now. Try again later.</span
          >
        }
        @default {
          <span i18n="@@serviceStatus.checking">Checking the service…</span>
        }
      }
    </p>
  `,
})
export class ServiceStatus {
  private readonly api = inject(Api);

  protected readonly readiness = resource({ loader: () => this.api.invoke(getReadiness) });
}
