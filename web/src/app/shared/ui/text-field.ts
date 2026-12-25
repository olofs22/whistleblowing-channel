import { ChangeDetectionStrategy, Component, input, model } from '@angular/core';

/** A text with a label, and optionally a hint and an error message. */
@Component({
  selector: 'ui-text-field',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <label class="block font-bold" [attr.for]="fieldId()">{{ label() }}</label>
    @if (hint(); as text) {
      <p class="mt-1 text-base text-ink-soft" [id]="fieldId() + '-hint'">{{ text }}</p>
    }
    @if (error(); as text) {
      <p class="mt-2 font-bold text-danger-800" role="alert" [id]="fieldId() + '-error'">
        {{ text }}
      </p>
    }
    <!-- No spell checking: some browsers send the text to an online service. -->
    @if (singleLine()) {
      <input
        #field
        type="text"
        class="mt-3 block w-full rounded-lg border border-ink-soft bg-white p-3 shadow-inner transition-shadow aria-invalid:border-2 aria-invalid:border-danger-800"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
        [id]="fieldId()"
        [value]="value()"
        [attr.aria-invalid]="error() ? true : null"
        [attr.aria-describedby]="describedBy()"
        (input)="value.set(field.value)"
      />
    } @else {
      <textarea
        #field
        class="mt-3 block w-full rounded-lg border border-ink-soft bg-white p-3 shadow-inner transition-shadow aria-invalid:border-2 aria-invalid:border-danger-800"
        autocomplete="off"
        spellcheck="false"
        [id]="fieldId()"
        [rows]="rows()"
        [value]="value()"
        [attr.aria-invalid]="error() ? true : null"
        [attr.aria-describedby]="describedBy()"
        (input)="value.set(field.value)"
      ></textarea>
    }
  `,
})
export class TextField {
  readonly fieldId = input.required<string>();
  readonly label = input.required<string>();
  readonly hint = input<string>();
  readonly error = input<string>();
  readonly singleLine = input(false);
  /** Only for texts with several lines. */
  readonly rows = input(4);
  readonly value = model.required<string>();

  protected describedBy(): string | null {
    const ids = [
      this.hint() ? `${this.fieldId()}-hint` : '',
      this.error() ? `${this.fieldId()}-error` : '',
    ];
    return ids.join(' ').trim() || null;
  }
}
