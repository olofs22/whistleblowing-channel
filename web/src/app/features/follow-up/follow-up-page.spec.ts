import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { ComponentFixture, TestBed } from '@angular/core/testing';
import { sendMessage, viewCase } from '../../api/functions';
import { CaseMessage, ReporterCase } from '../../api/models';
import { FollowUpPage } from './follow-up-page';

const CASE: ReporterCase = {
  receivedOn: '2027-01-10',
  deadlines: {
    acknowledgement: { due: '2027-01-17', status: 'open' },
    feedback: { due: '2027-04-17', status: 'open' },
  },
  messages: [
    { author: 'case_handler', kind: 'message', sentOn: '2027-01-12', text: 'Which warehouse?' },
  ],
};

describe('FollowUpPage', () => {
  let fixture: ComponentFixture<FollowUpPage>;
  let page: HTMLElement;
  let http: HttpTestingController;

  beforeEach(async () => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    http = TestBed.inject(HttpTestingController);
    fixture = TestBed.createComponent(FollowUpPage);
    page = fixture.nativeElement as HTMLElement;
    document.body.append(page);
    await fixture.whenStable();
  });

  afterEach(() => http.verify());

  const alert = () => page.querySelector('[role=alert]')?.textContent;

  async function settle(): Promise<void> {
    await new Promise((resolve) => setTimeout(resolve));
    await fixture.whenStable();
  }

  async function write(selector: 'input' | 'textarea', text: string): Promise<void> {
    const field = page.querySelector(selector)!;
    field.value = text;
    field.dispatchEvent(new Event('input'));
    await fixture.whenStable();
  }

  async function submit(): Promise<void> {
    page.querySelector<HTMLButtonElement>('button[type=submit]')!.click();
    await settle();
  }

  async function openCase(shown = CASE): Promise<void> {
    await write('input', 'ABCD-EFGH');
    await submit();
    const request = http.expectOne(viewCase.PATH);
    expect(request.request.body).toEqual({ receiptCode: 'ABCD-EFGH' });
    request.flush(shown);
    await settle();
  }

  it('shows the case and moves focus to its heading', async () => {
    await openCase();
    expect(document.activeElement?.textContent.trim()).toBe('Your case');
    expect(page.textContent).toContain('January 17, 2027');
    expect(page.textContent).toContain('April 17, 2027');
    expect(page.querySelector('ol')?.textContent).toMatch(/Case handler.*Which warehouse\?/s);
  });

  it('shows when the receipt was confirmed and feedback was given', async () => {
    await openCase({
      ...CASE,
      deadlines: {
        acknowledgement: { due: '2027-01-17', doneOn: '2027-01-12', status: 'met' },
        feedback: { due: '2027-04-12', doneOn: '2027-02-01', status: 'met' },
      },
      messages: [
        { author: 'case_handler', kind: 'acknowledgement', sentOn: '2027-01-12', text: 'Thanks' },
        { author: 'case_handler', kind: 'feedback', sentOn: '2027-02-01', text: 'Stopped' },
      ],
    });
    const dates = page.querySelector('dl')!.textContent;
    expect(dates).toMatch(/We confirmed.*January 12, 2027.*We told you.*February 1, 2027/s);
    expect(dates).not.toContain('Last day');
    const messages = [...page.querySelectorAll('ol li')].map((item) => item.textContent);
    expect(messages[0]).toMatch(/Confirmation of receipt.*Thanks/s);
    expect(messages[1]).toMatch(/Feedback.*Stopped/s);
  });

  it('asks for a code without calling the service', async () => {
    await submit();
    expect(alert()).toContain('Enter your receipt code');
  });

  it.each([
    [404, 'case_not_found', 'cannot find a case'],
    [409, 'case_full', 'cannot take more messages'],
    [503, 'service_unavailable', 'did not answer'],
    [404, 'not_found', 'did not answer'],
    [429, undefined, 'Many requests'],
  ])('explains the answer %i %s', async (status, code, message) => {
    await write('input', 'ABCD');
    await submit();
    http
      .expectOne(viewCase.PATH)
      .flush(code ? { status, code, title: '' } : null, { status, statusText: 'Error' });
    await settle();
    expect(alert()).toContain(message);
  });

  // JavaScript trims U+FEFF, but the server does not.
  it('sends the code without surrounding whitespace', async () => {
    await write('input', '\uFEFF ABCD-EFGH \uFEFF');
    await submit();
    const request = http.expectOne(viewCase.PATH);
    expect(request.request.body).toEqual({ receiptCode: 'ABCD-EFGH' });
    request.flush(CASE);
    await settle();
  });

  it('uses the code that opened the case, even if the field has changed since', async () => {
    await write('input', 'ABCD-EFGH');
    await submit();
    await write('input', 'something else');
    http.expectOne(viewCase.PATH).flush(CASE);
    await settle();
    await write('textarea', 'The old one');
    await submit();
    const request = http.expectOne(sendMessage.PATH);
    expect(request.request.body).toEqual({ receiptCode: 'ABCD-EFGH', text: 'The old one' });
    request.flush(null, { status: 503, statusText: 'Error' });
    await settle();
  });

  it('sends a message and shows the updated case', async () => {
    await openCase();
    await write('textarea', 'The old one');
    expect(fixture.componentInstance.hasUnsavedWork()).toBe(true);
    await submit();
    const request = http.expectOne(sendMessage.PATH);
    expect(request.request.body).toEqual({ receiptCode: 'ABCD-EFGH', text: 'The old one' });
    request.flush(null, { status: 204, statusText: 'No Content' });
    await settle();
    const sent: CaseMessage = {
      author: 'reporter',
      kind: 'message',
      sentOn: '2027-01-13',
      text: 'The old one',
    };
    http.expectOne(viewCase.PATH).flush({ ...CASE, messages: [...CASE.messages, sent] });
    await settle();

    expect(page.querySelectorAll('ol li')).toHaveLength(2);
    expect(page.querySelector('[role=status]')?.textContent).toContain('has been sent');
    expect(fixture.componentInstance.hasUnsavedWork()).toBe(false);
  });

  // JavaScript trims U+FEFF, but the server does not.
  it('sends the message without surrounding whitespace, like the length check', async () => {
    await openCase();
    await write('textarea', '\uFEFF \n' + 'a'.repeat(5_000) + '\n \uFEFF');
    await submit();
    const request = http.expectOne(sendMessage.PATH);
    expect(request.request.body).toEqual({ receiptCode: 'ABCD-EFGH', text: 'a'.repeat(5_000) });
    request.flush(null, { status: 503, statusText: 'Error' });
    await settle();
  });

  it('does not call a sent message a failure when the case cannot be refreshed', async () => {
    await openCase();
    await write('textarea', 'The old one');
    await submit();
    http.expectOne(sendMessage.PATH).flush(null, { status: 204, statusText: 'No Content' });
    await settle();
    http.expectOne(viewCase.PATH).flush(null, { status: 503, statusText: 'Error' });
    await settle();
    expect(alert()).toBeUndefined();
    expect(page.querySelector('[role=status]')?.textContent).toContain('has been sent');
  });

  it('keeps the message when sending fails', async () => {
    await openCase();
    await write('textarea', 'The old one');
    await submit();
    http.expectOne(sendMessage.PATH).flush(null, { status: 503, statusText: 'Error' });
    await settle();
    expect(alert()).toContain('did not answer');
    expect(page.querySelector('textarea')?.value).toBe('The old one');
  });

  it('forgets the code when the case is closed', async () => {
    await openCase();
    page.querySelector<HTMLButtonElement>('button[type=button]')!.click();
    await settle();
    expect(page.querySelector('input')?.value).toBe('');
    expect(page.textContent).not.toContain('Which warehouse?');
  });
});
