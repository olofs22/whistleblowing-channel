import { CanDeactivateFn } from '@angular/router';

/** A page that can hold something that is lost when the reporter leaves it. */
export interface UnsavedWork {
  hasUnsavedWork(): boolean;
}

/** Links inside the site. The pages themselves handle closing the tab and switching language. */
export const unsavedWorkGuard: CanDeactivateFn<UnsavedWork> = (page) =>
  !page.hasUnsavedWork() ||
  window.confirm(
    $localize`:@@unsavedWork.leave:If you leave this page, you lose what is on it. Do you want to leave?`,
  );
