import { expect, test } from '@playwright/test';

const texts = {
  en: { ok: 'The service is working.', unavailable: /not available right now/ },
  sv: { ok: 'Tjänsten fungerar.', unavailable: /inte tillgänglig just nu/ },
};

for (const [locale, { ok, unavailable }] of Object.entries(texts)) {
  test(`/${locale}/ shows that the service works`, async ({ page }) => {
    await page.goto(`/${locale}/`);
    await expect(page.getByRole('status')).toHaveText(ok);
  });

  test(`/${locale}/ shows that the service is unavailable`, async ({ page }) => {
    await page.route('**/api/health/ready', (route) =>
      route.fulfill({
        status: 503,
        contentType: 'application/problem+json',
        json: { status: 503, code: 'service_unavailable', title: 'Service unavailable' },
      }),
    );
    await page.goto(`/${locale}/`);
    await expect(page.getByRole('status')).toHaveText(unavailable);
  });
}
