import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { session, start } from '../../api/functions';
import { StaffPage } from './staff-page';

describe('StaffPage', () => {
  async function submit() {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    const http = TestBed.inject(HttpTestingController);
    const fixture = TestBed.createComponent(StaffPage);
    const page = fixture.nativeElement as HTMLElement;
    const settle = async () => {
      await new Promise((resolve) => setTimeout(resolve));
      await fixture.whenStable();
    };
    await settle();
    http.expectOne(session.PATH).flush(null, { status: 401, statusText: 'Error' });
    await settle();

    const account = page.querySelector<HTMLInputElement>('#account')!;
    account.value = '01234567-89ab-cdef-0123-456789abcdef';
    page.querySelector<HTMLButtonElement>('button[type=submit]')!.click();
    return { http, page, settle };
  }

  it('does not blame the service when the browser cannot use the passkey', async () => {
    const { http, page, settle } = await submit();
    // The test environment has no passkeys, so the browser step fails as when someone cancels it.
    http.expectOne(start.PATH).flush({ publicKey: {} });
    await settle();
    expect(page.querySelector('[role=alert]')!.textContent).toContain('Check your details');
  });

  for (const [status, message] of [
    [400, 'Check your details'],
    [401, 'Check your details'],
    [0, 'not available'],
    [429, 'not available'],
    [504, 'not available'],
  ] as const) {
    it(`says "${message}" when sign-in fails with ${status}`, async () => {
      const { http, page, settle } = await submit();
      const request = http.expectOne(start.PATH);
      if (status) request.flush(null, { status, statusText: 'Error' });
      else request.error(new ProgressEvent('error'));
      await settle();
      expect(page.querySelector('[role=alert]')!.textContent).toContain(message);
    });
  }
});
