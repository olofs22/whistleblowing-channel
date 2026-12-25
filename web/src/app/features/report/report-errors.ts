import { HttpErrorResponse } from '@angular/common/http';

const SEND_FAILED = $localize`:@@report.error.sendFailed:We could not send the report. Your text is still here. Try again in a moment.`;
const TOO_MANY = $localize`:@@report.error.tooMany:Many reports have been sent from your network. Your text is still here. Wait a few minutes and try again.`;
const EMPTY = $localize`:@@report.error.empty:Describe what happened.`;
const TOO_LONG = $localize`:@@report.error.tooLongOnServer:A text is too long. Go back and shorten it.`;

const MESSAGES: Partial<Record<string, string>> = {
  report_empty: EMPTY,
  report_too_long: TOO_LONG,
  payload_too_large: TOO_LONG,
};

/** Translates the stable code in the API's answer (ADR 0007). */
export function submitErrorMessage(error: unknown): string {
  if (!(error instanceof HttpErrorResponse)) return SEND_FAILED;
  if (error.status === 429) return TOO_MANY;
  const code = (error.error as { code?: unknown } | null)?.code;
  return (typeof code === 'string' && MESSAGES[code]) || SEND_FAILED;
}

/** The server enforces the same limits. It counts characters, not UTF-16 units. */
export function lengthError(text: string, max: number): string | undefined {
  const excess = Array.from(text.trim()).length - max;
  return excess > 0
    ? $localize`:@@report.error.tooLong:The text is too long. Characters to remove: ${excess}:excess:.`
    : undefined;
}

export function emptyError(text: string): string | undefined {
  return text.trim() ? undefined : EMPTY;
}
