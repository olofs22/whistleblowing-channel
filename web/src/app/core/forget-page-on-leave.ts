/**
 * Browsers can keep a page in memory when someone leaves the site, and show it again with the back button. On a shared
 * computer that could show a report, a receipt code or a case, so the page is hidden and starts again empty.
 */
export function forgetPageOnLeave(): void {
  window.addEventListener('pagehide', (event) => {
    if (event.persisted) document.documentElement.hidden = true;
  });
  window.addEventListener('pageshow', (event) => {
    if (event.persisted) window.location.reload();
  });
}
