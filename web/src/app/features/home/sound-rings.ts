import { ChangeDetectionStrategy, Component } from '@angular/core';
import { Whistle } from '../../shared/ui/whistle';

/**
 * Decoration: rings of sound that spread from a whistle on the start page, like layers of paper.
 * They are lighter than the surface, so that text on top of them stays easy to read.
 */
@Component({
  selector: 'app-sound-rings',
  imports: [Whistle],
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { class: 'pointer-events-none absolute overflow-hidden', 'aria-hidden': 'true' },
  template: `
    @for (ring of rings; track $index) {
      <div
        class="absolute top-1/3 left-full -translate-1/2 rounded-full sm:left-[88%]"
        [class]="ring"
      >
        <div class="animate-ring size-full rounded-full bg-white/20 shadow-paper"></div>
      </div>
    }
    <!-- Smaller screens have no room beside the text. The start page shows a small whistle there. -->
    <ui-whistle
      class="absolute top-1/3 left-[88%] hidden w-36 -translate-1/2 -rotate-6 lg:block xl:w-52"
    />
  `,
})
export class SoundRings {
  /** From the outside in. The inner rings start first. */
  protected readonly rings = [
    'size-[68rem] [--delay:360ms]',
    'size-[48rem] [--delay:240ms]',
    'size-[31rem] [--delay:120ms]',
    'size-[17rem] [--delay:0ms]',
  ];
}
