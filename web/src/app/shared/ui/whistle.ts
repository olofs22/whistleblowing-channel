import { ChangeDetectionStrategy, Component } from '@angular/core';

/** Decoration: a whistle that shakes once when it appears. */
@Component({
  selector: 'ui-whistle',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { class: 'block', 'aria-hidden': 'true' },
  template: `
    <svg
      viewBox="0 0 128 104"
      class="w-full origin-[60%_60%] animate-whistle stroke-ink [stroke-linecap:round] [stroke-linejoin:round]"
      fill="none"
      stroke-width="5"
    >
      <circle cx="113" cy="39" r="9" />
      <path
        class="fill-white"
        d="M12 24h62a35 35 0 1 1-35 35v-7H12a6 6 0 0 1-6-6V30a6 6 0 0 1 6-6Z"
      />
      <path d="M42 24v13h15" />
      <circle class="fill-sun-300" cx="74" cy="61" r="14" />
    </svg>
  `,
})
export class Whistle {}
