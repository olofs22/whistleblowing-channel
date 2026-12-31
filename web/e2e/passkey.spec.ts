import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { createHash, randomBytes, randomUUID } from 'node:crypto';

// Only provision a temporary handler when explicitly targeting a disposable Compose database.
const db = process.env['PASSKEY_TEST_DB'];
const origin = 'http://localhost:8080';
test.use({ trace: 'off' });

function sql(input: string) {
  if (!db) throw new Error('Missing disposable test database');
  execFileSync(
    'docker',
    ['exec', '-i', db, 'psql', '-U', 'whistleblowing', '-v', 'ON_ERROR_STOP=1'],
    {
      input,
      stdio: ['pipe', 'ignore', 'pipe'],
    },
  );
}

test('enroll, sign out, sign in with the passkey and revoke access', async ({ page, context }) => {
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
    sql(`UPDATE staff_accounts SET enabled=false WHERE id='${account}';`);
    await page.reload();
    await expect(page.locator('#account')).toBeVisible();
  } finally {
    sql(`DELETE FROM staff_accounts WHERE id='${account}';`);
  }
});
