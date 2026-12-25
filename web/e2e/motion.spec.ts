import { expect, test } from '@playwright/test';

test.describe('with motion', () => {
  test.use({ contextOptions: { reducedMotion: 'no-preference' } });

  test('pages and steps can be used, and all motion ends', async ({ page }) => {
    await page.goto('/en/');
    await page.getByRole('link', { name: 'Start a report' }).click();
    await page.getByRole('textbox').fill('Test');
    await page.getByRole('button', { name: 'Continue' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
    await page.getByRole('button', { name: 'Back' }).click();
    await expect(page.getByRole('textbox')).toHaveValue('Test');
    await expect.poll(() => page.evaluate(() => document.getAnimations().length)).toBe(0);
  });
});

test('nothing moves for people who have asked for less motion', async ({ page }) => {
  await page.goto('/en/');
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  expect(await page.evaluate(() => document.getAnimations().length)).toBe(0);
});
