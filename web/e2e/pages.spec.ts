import { AxeBuilder } from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

const pages = [
  { locale: 'en', path: '/', title: /^Start – Whistleblowing channel$/ },
  { locale: 'en', path: '/report', title: /^Submit a report/ },
  { locale: 'en', path: '/follow-up', title: /^Follow your case/ },
  { locale: 'en', path: '/unknown/page', title: /^Page not found/ },
  { locale: 'sv', path: '/', title: /^Start – Visselblåsarkanal$/ },
  { locale: 'sv', path: '/report', title: /^Lämna en rapport/ },
  { locale: 'sv', path: '/follow-up', title: /^Följ ditt ärende/ },
  { locale: 'sv', path: '/unknown/page', title: /^Sidan hittades inte/ },
];

for (const { locale, path, title } of pages) {
  test.describe(`/${locale}${path}`, () => {
    const problems: string[] = [];

    test.beforeEach(async ({ page }) => {
      problems.length = 0;
      // Also catches resources blocked by the Content Security Policy.
      page.on('console', (message) => {
        if (['error', 'warning'].includes(message.type())) problems.push(message.text());
      });
      page.on('pageerror', (error) => problems.push(error.message));
      await page.goto(`/${locale}${path}`);
      await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    });

    test.afterEach(() => expect(problems).toEqual([]));

    test('is shown in the right language', async ({ page }) => {
      await expect(page).toHaveTitle(title);
      await expect(page.locator('html')).toHaveAttribute('lang', locale);
    });

    test('has no detectable accessibility problems', async ({ page }) => {
      const { violations } = await new AxeBuilder({ page }).analyze();
      expect(violations).toEqual([]);
    });

    test('can be used with the keyboard', async ({ page }) => {
      for (const link of await page.getByRole('link').all()) {
        await page.keyboard.press('Tab');
        await expect(link).toBeFocused();
        await expect(link).toHaveCSS('outline-style', 'solid');
      }
    });

    test('fits a 320 px wide screen', async ({ page }) => {
      await page.setViewportSize({ width: 320, height: 640 });
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - window.innerWidth,
      );
      expect(overflow).toBeLessThanOrEqual(0);
    });

    test('keeps the page when the language is switched', async ({ page }) => {
      const other = locale === 'en' ? 'sv' : 'en';
      await page.locator(`nav a[lang="${other}"]`).click();
      await expect(page).toHaveURL(`/${other}${path}`);
      await expect(page.locator('html')).toHaveAttribute('lang', other);
    });
  });
}
