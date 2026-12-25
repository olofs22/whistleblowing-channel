import { HttpErrorResponse } from '@angular/common/http';

const NOT_FOUND = $localize`:@@followUp.error.notFound:We cannot find a case with that code.`;
const TOO_MANY = $localize`:@@followUp.error.tooMany:Many requests have been made from your network. Wait a few minutes and try again.`;
const FULL = $localize`:@@followUp.error.caseFull:This case cannot take more messages from you. You can still read it here. Send a new report if you need to tell us more.`;
const UNAVAILABLE = $localize`:@@followUp.error.unavailable:The service did not answer as it should. Try again in a moment.`;

/** Never says that a code is wrong when the service has failed. */
export function followUpErrorMessage(error: unknown): string {
  if (!(error instanceof HttpErrorResponse)) return UNAVAILABLE;
  if (error.status === 429) return TOO_MANY;
  const code = (error.error as { code?: unknown } | null)?.code;
  if (code === 'case_full') return FULL;
  return code === 'case_not_found' ? NOT_FOUND : UNAVAILABLE;
}
