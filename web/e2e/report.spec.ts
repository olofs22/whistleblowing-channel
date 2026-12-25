import { AxeBuilder } from '@axe-core/playwright';
import { Page, expect, test } from '@playwright/test';

const texts = {
  en: {
    start: 'Start a report',
    next: 'Continue',
    send: 'Send the report',
    saved: 'I have saved the code',
    done: 'Go to the start page',
    failed: /could not send/,
  },
  sv: {
    start: 'Börja rapportera',
    next: 'Fortsätt',
    send: 'Skicka rapporten',
    saved: 'Jag har sparat koden',
    done: 'Gå till startsidan',
    failed: /kunde inte skicka/,
  },
};

async function check(page: Page): Promise<void> {
  await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(0);
}

for (const [locale, text] of Object.entries(texts)) {
  const next = (page: Page) => page.getByRole('button', { name: text.next }).click();

  test(`/${locale}/ a report can be submitted on a small screen`, async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto(`/${locale}/`);
    await page.getByRole('link', { name: text.start }).click();

    await page.getByRole('textbox').fill('Test report from the browser tests');
    await next(page);
    await check(page);
    await page.getByRole('textbox').fill('a'.repeat(100));
    await next(page);
    await check(page);
    await next(page);
    await check(page);
    await page.getByRole('button', { name: text.send }).click();

    await expect(page.getByTestId('receipt-code')).toHaveText(
      /^([0-9A-HJKMNP-TV-Z]{4}-){4}[0-9A-HJKMNP-TV-Z]{4}$/,
    );
    await check(page);
    expect(page.url()).toMatch(/\/report$/);
    expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);

    await page.getByRole('checkbox', { name: text.saved }).check();
    await page.getByRole('link', { name: text.done }).click();
    await expect(page).toHaveURL(`/${locale}/`);
  });

  test(`/${locale}/ the text is kept when sending fails`, async ({ page }) => {
    await page.route('**/api/reports', (route) => route.fulfill({ status: 503 }));
    await page.goto(`/${locale}/report`);
    await page.getByRole('textbox').fill('Keep this text');
    await next(page);
    await next(page);
    await next(page);
    await page.getByRole('button', { name: text.send }).click();
    await expect(page.getByRole('alert')).toHaveText(text.failed);
    await expect(page.getByText('Keep this text')).toBeVisible();
  });
}

for (const [action, selector] of [
  ['switching language', 'nav a[lang="sv"]'],
  ['following a link', 'header a[href="/en/"]'],
]) {
  test(`warns before ${action} loses a text`, async ({ page }) => {
    await page.goto('/en/report');
    await page.getByRole('textbox').fill('Do not lose this');
    const dialogs: string[] = [];
    page.on('dialog', async (dialog) => {
      dialogs.push(dialog.type());
      await dialog.dismiss();
    });
    await page.locator(selector).click();
    await expect.poll(() => dialogs).toHaveLength(1);
    await expect(page).toHaveURL('/en/report');
    await expect(page.getByRole('textbox')).toHaveValue('Do not lose this');
  });
}
