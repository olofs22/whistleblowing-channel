import { CanDeactivateFn } from '@angular/router';
import type { ReportPage } from './report-page';

/** Links inside the site. The page itself handles closing the tab and switching language. */
export const unsavedWorkGuard: CanDeactivateFn<ReportPage> = (page) =>
  !page.hasUnsavedWork() ||
  window.confirm(
    $localize`:@@report.leave:If you leave this page, your text or receipt code will be lost. Do you want to leave?`,
  );
