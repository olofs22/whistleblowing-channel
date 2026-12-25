import { expect, test } from '@playwright/test';

// Playwright turns off the back/forward cache, but the browsers that people use have it.
test.use({ launchOptions: { ignoreDefaultArgs: ['--disable-back-forward-cache'] } });

test('the back button does not bring back an open case', async ({ page, request }) => {
  const answer = await request.post('/api/reports', { data: { whatHappened: 'Test' } });
  const { receiptCode } = (await answer.json()) as { receiptCode: string };
  await page.goto('/en/follow-up');
  await page.getByRole('textbox').fill(receiptCode);
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', { name: 'Your case', exact: true })).toBeVisible();

  await page.goto('about:blank');
  await page.goBack();
  await expect(page.getByRole('textbox', { name: 'Receipt code' })).toHaveValue('');
  await expect(page.getByRole('heading', { name: 'Your case', exact: true })).toBeHidden();
});
