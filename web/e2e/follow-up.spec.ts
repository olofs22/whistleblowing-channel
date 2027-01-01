import { AxeBuilder } from '@axe-core/playwright';
import { Page, expect, test } from '@playwright/test';

const texts = {
  en: {
    open: 'Open the case',
    title: 'Your case',
    send: 'Send the message',
    sent: 'Your message has been sent.',
    you: /^You/,
    close: 'Close the case',
    notFound: 'We cannot find a case with that code.',
    date: /[A-Z][a-z]+ \d{1,2}, \d{4}/,
  },
  sv: {
    open: 'Öppna ärendet',
    title: 'Ditt ärende',
    send: 'Skicka meddelandet',
    sent: 'Ditt meddelande är skickat.',
    you: /^Du/,
    close: 'Stäng ärendet',
    notFound: 'Vi hittar inget ärende med den koden.',
    date: /\d{1,2} [a-z]+ \d{4}/,
  },
};

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(0);
}

for (const [locale, text] of Object.entries(texts)) {
  test(`/${locale}/ a reporter can follow a case and send a message`, async ({ page, request }) => {
    const report = { whatHappened: 'Test report from the browser tests' };
    const answer = await request.post('/api/reports', { data: report });
    const { receiptCode } = (await answer.json()) as { receiptCode: string };

    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto(`/${locale}/follow-up`);
    // The way the code is shown on the receipt, and with other mistakes that people make.
    await page.getByRole('textbox').fill(` ${receiptCode.toLowerCase().replace(/(.{4})/g, '$1-')}`);
    await page.keyboard.press('Enter');
    await expect(page.getByRole('heading', { name: text.title })).toBeFocused();
    await expect(page.locator('dd').first()).toHaveText(text.date);
    await expectAccessible(page);

    await page.getByRole('textbox').fill('First line\nSecond line');
    await page.getByRole('button', { name: text.send }).click();
    await expect(page.getByRole('status')).toHaveText(text.sent);
    await expect(page.getByRole('listitem').filter({ hasText: 'Second line' })).toHaveText(
      text.you,
      { useInnerText: true },
    );
    await expectAccessible(page);
    expect(page.url()).toMatch(/\/follow-up$/);
    expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);

    await page.getByRole('button', { name: text.close }).click();
    await expect(page.getByRole('textbox')).toHaveValue('');
  });

  test(`/${locale}/ a wrong code is explained`, async ({ page }) => {
    await page.goto(`/${locale}/follow-up`);
    await page.getByRole('textbox').fill('0000-0000-0000-0000-0000');
    await page.getByRole('button', { name: text.open }).click();
    await expect(page.getByRole('alert')).toHaveText(text.notFound);
  });
}
