import { expect, test } from '@playwright/test';

for (const [header, location] of [
  ['sv-SE,sv;q=0.9,en;q=0.8', '/sv/'],
  ['en-GB,en;q=0.9', '/en/'],
  ['de-DE', '/en/'],
]) {
  test(`redirects a browser that prefers ${header} to ${location}`, async ({ request }) => {
    const response = await request.get('/', {
      headers: { 'Accept-Language': header },
      maxRedirects: 0,
    });
    expect(response.status()).toBe(302);
    expect(response.headers()['location']).toBe(location);
  });
}

test('sends security headers', async ({ request }) => {
  const headers = (await request.get('/en/')).headers();
  expect(headers['content-security-policy']).toContain("default-src 'none'");
  expect(headers['content-security-policy']).not.toContain('unsafe');
  expect(headers['referrer-policy']).toBe('no-referrer');
  expect(headers['x-content-type-options']).toBe('nosniff');
});

test('answers 404 for a missing script', async ({ request }) => {
  expect((await request.get('/en/missing.js')).status()).toBe(404);
});

test('forwards unknown API paths and gets a problem back', async ({ request }) => {
  const response = await request.get('/api/unknown');
  expect(response.status()).toBe(404);
  expect(response.headers()['content-type']).toBe('application/problem+json');
  expect(await response.json()).toMatchObject({ code: 'not_found' });
});
