import { test, expect } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import { execFileSync } from 'node:child_process';
import { createHash, randomBytes, randomUUID } from 'node:crypto';

// Only provision a temporary handler when explicitly targeting a disposable Compose database.
const db = process.env['PASSKEY_TEST_DB'];
const origin = 'http://localhost:8080';
test.use({ trace: 'off' });

function sql(input: string) {
  if (!db) throw new Error('Missing disposable test database');
  return execFileSync(
    'docker',
    ['exec', '-i', db, 'psql', '-Atq', '-U', 'whistleblowing', '-v', 'ON_ERROR_STOP=1'],
    {
      input,
      encoding: 'utf8',
    },
  );
}

test('enroll, reply to an assigned report, sign out, sign in and revoke access', async ({
  page,
  context,
  browser,
}) => {
  test.skip(!db, 'Requires PASSKEY_TEST_DB in a disposable Compose environment');
  const account = randomUUID();
  const invitation = randomBytes(32).toString('hex');
  const hash = createHash('sha256').update(invitation).digest('hex');
  const cdp = await context.newCDPSession(page);
  await cdp.send('WebAuthn.enable');
  await cdp.send('WebAuthn.addVirtualAuthenticator', {
    options: {
      protocol: 'ctap2',
      transport: 'internal',
      hasResidentKey: true,
      hasUserVerification: true,
      isUserVerified: true,
      automaticPresenceSimulation: true,
    },
  });
  sql(`BEGIN;
    INSERT INTO staff_accounts (id, role) VALUES ('${account}', 'handler');
    INSERT INTO staff_invitations VALUES ('${account}', decode('${hash}', 'hex'), now() + interval '10 minutes');
    COMMIT;`);
  try {
    // Run this fixture alone so only the synthetic report can be assigned.
    const ids = () => sql('SELECT id FROM cases;').trim().split(/\s+/).filter(Boolean);
    const before = new Set(ids());
    const reporter = await (await browser.newContext()).newPage();
    const submitted = await reporter.request.post(origin + '/api/reports', {
      data: { whatHappened: 'Fictional procurement issue', whereAndWhen: 'Demo office' },
    });
    expect(submitted.status()).toBe(201);
    const { receiptCode } = await submitted.json();
    const created = ids().filter((id) => !before.has(id));
    if (created.length !== 1) throw new Error('Expected only the test report');
    const id = created[0];
    sql(`INSERT INTO case_assignments(case_id, account_id) VALUES ('${id}', '${account}');`);
    await page.goto(origin + '/en/staff');
    await page.locator('#account').fill(account);
    await page.getByRole('checkbox').check();
    await page.locator('#invitation').fill(invitation);
    const registration = page.waitForRequest((request) =>
      request.url().endsWith('/api/staff/finish'),
    );
    await page.getByRole('button', { name: 'Create passkey and sign in' }).click();
    const out = page.getByRole('button', { name: 'Sign out' });
    await expect(out).toBeVisible();
    const request = await registration;
    const replay = await page.request.post(origin + '/api/staff/finish', {
      headers: { Origin: origin, Cookie: (await request.allHeaders())['cookie'] },
      data: request.postDataJSON(),
    });
    expect(replay.status()).toBe(401);
    const cookie = (await context.cookies()).find((c) => c.name === '__Host-staff-session');
    expect(cookie?.secure && cookie.httpOnly && cookie.sameSite === 'Strict').toBe(true);
    const denied = await page.request.post(origin + '/api/staff/logout', {
      headers: { Origin: 'https://invalid.example' },
    });
    expect(denied.status()).toBe(401);
    await page.getByRole('button', { name: /Open case/ }).click();
    await expect(page.getByText('Fictional procurement issue')).toBeVisible();
    await expect(page.locator('dd')).toHaveCount(3);
    await expect(page.getByText('Demo office')).toBeVisible();
    await expect(page.locator('#reply')).toBeVisible();
    expect((await new AxeBuilder({ page }).analyze()).violations.map((v) => v.id)).toEqual([]);
    await page.locator('#reply').fill('We are looking into the purchase.');
    await page.getByRole('button', { name: 'Send reply' }).click();
    await expect(page.getByText('Reply sent.')).toBeVisible();
    await reporter.goto(origin + '/en/follow-up');
    await reporter.getByRole('textbox').fill(receiptCode);
    await reporter.keyboard.press('Enter');
    await expect(
      reporter.getByRole('listitem').filter({ hasText: 'We are looking into the purchase.' }),
    ).toBeVisible();
    page.on('dialog', (dialog) => void dialog.accept());
    await page.getByRole('radio', { name: /^Confirmation/ }).check();
    await expect(page.locator('#reply')).toHaveValue(/^We have received your report/);
    expect((await new AxeBuilder({ page }).analyze()).violations.map((v) => v.id)).toEqual([]);
    await page.getByRole('button', { name: 'Send reply' }).click();
    await expect(page.getByText('Receipt confirmed')).toBeVisible();
    await expect(page.getByRole('radio', { name: /^Confirmation/ })).toHaveCount(0);
    await page.getByRole('radio', { name: /^Feedback/ }).check();
    await page.locator('#reply').fill('We have stopped the purchase.');
    await page.getByRole('button', { name: 'Send reply' }).click();
    await expect(page.getByText('Feedback given')).toBeVisible();
    await reporter.reload();
    await reporter.getByRole('textbox').fill(receiptCode);
    await reporter.keyboard.press('Enter');
    await expect(reporter.getByText('We told you what we have done')).toBeVisible();
    await expect(
      reporter.getByRole('listitem').filter({ hasText: 'Confirmation of receipt' }),
    ).toContainText('We have received your report.');
    expect((await new AxeBuilder({ page: reporter }).analyze()).violations).toEqual([]);
    await reporter.close();
    await page.reload();
    await out.click();
    await expect(page.locator('#account')).toBeVisible();
    const oldSession = await page.request.post(origin + '/api/staff/session', {
      headers: { Origin: origin, Cookie: '__Host-staff-session=' + cookie?.value },
    });
    expect(oldSession.status()).toBe(401);
    const reused = await page.request.post(origin + '/api/staff/start', {
      headers: { Origin: origin },
      data: { account, invitation },
    });
    expect(reused.status()).toBe(401);
    await page.goto(origin + '/sv/staff');
    await page.locator('#account').fill(account);
    await page.getByRole('button', { name: 'Logga in med passnyckel' }).click();
    await expect(page.getByRole('button', { name: 'Logga ut' })).toBeVisible();
    await page.setViewportSize({ width: 375, height: 820 });
    await page.getByRole('button', { name: /Öppna ärende/ }).click();
    await expect(page.getByText('We are looking into the purchase.')).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
    sql(`UPDATE staff_accounts SET enabled=false WHERE id='${account}';`);
    const revoked = page.waitForResponse((response) => response.url().endsWith('/api/staff/case'));
    await page.getByRole('button', { name: 'Uppdatera' }).click();
    expect((await revoked).status()).toBe(401);
    await expect(page.locator('#account')).toBeVisible();
    await expect(page.getByText('Fictional procurement issue')).toHaveCount(0);
  } finally {
    sql(`DELETE FROM staff_accounts WHERE id='${account}';`);
  }
});
