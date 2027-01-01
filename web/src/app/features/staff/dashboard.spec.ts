import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { assignedCases, handlerCase, reply } from '../../api/functions';
import { AssignedCase, StaffCase } from '../../api/models';
import { Dashboard } from './dashboard';

const DATES: AssignedCase = {
  id: '01234567-89ab-cdef-0123-456789abcdef',
  receivedOn: '2027-01-10',
  acknowledgementDue: '2027-01-17',
  feedbackDue: '2027-04-17',
};
const CASE: StaffCase = { dates: DATES, whatHappened: 'Bribes', messages: [] };

describe('Dashboard', () => {
  // JavaScript trims U+FEFF, but the server does not.
  it('sends the reply without surrounding whitespace, like the length check', async () => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    const http = TestBed.inject(HttpTestingController);
    const fixture = TestBed.createComponent(Dashboard);
    const page = fixture.nativeElement as HTMLElement;
    const settle = async () => {
      await new Promise((resolve) => setTimeout(resolve));
      await fixture.whenStable();
    };

    await settle();
    http.expectOne(assignedCases.PATH).flush([DATES]);
    await settle();
    page.querySelector<HTMLButtonElement>('h3 button')!.click();
    http.expectOne(handlerCase.PATH).flush(CASE);
    await settle();

    const field = page.querySelector('textarea')!;
    field.value = '\uFEFF \n' + 'a'.repeat(5_000) + '\n \uFEFF';
    field.dispatchEvent(new Event('input'));
    await settle();
    page.querySelector<HTMLButtonElement>('button[type=submit]')!.click();

    const request = http.expectOne(reply.PATH);
    expect(request.request.body).toEqual({ id: DATES.id, text: 'a'.repeat(5_000) });
    request.flush(null, { status: 503, statusText: 'Error' });
    await settle();
    http.verify();
  });
});
