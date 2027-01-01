import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { ComponentFixture, TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { submitReport } from '../../api/functions';
import { ReportPage } from './report-page';

describe('ReportPage', () => {
  let fixture: ComponentFixture<ReportPage>;
  let page: HTMLElement;
  let http: HttpTestingController;

  beforeEach(async () => {
    TestBed.configureTestingModule({
      providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()],
    });
    http = TestBed.inject(HttpTestingController);
    fixture = TestBed.createComponent(ReportPage);
    page = fixture.nativeElement as HTMLElement;
    document.body.append(page);
    await fixture.whenStable();
  });

  afterEach(() => http.verify());

  const heading = () => page.querySelector('h1')?.textContent.trim();

  async function write(text: string): Promise<void> {
    const field = page.querySelector('textarea')!;
    field.value = text;
    field.dispatchEvent(new Event('input'));
    await fixture.whenStable();
  }

  async function press(name: string): Promise<void> {
    const button = Array.from(page.querySelectorAll('button')).find(
      (candidate) => candidate.textContent.trim() === name,
    );
    button!.click();
    await fixture.whenStable();
  }

  async function goToReview(text = 'Bribes'): Promise<void> {
    await write(text);
    await press('Continue');
    await press('Continue');
    await press('Continue');
  }

  async function settle(): Promise<void> {
    await new Promise((resolve) => setTimeout(resolve));
    await fixture.whenStable();
  }

  it('requires a description, and links the error to the field', async () => {
    await press('Continue');
    expect(heading()).toBe('What happened?');
    const field = page.querySelector('textarea')!;
    expect(field.getAttribute('aria-invalid')).toBe('true');
    expect(field.getAttribute('aria-describedby')).toContain('what-happened-error');
    expect(page.querySelector('#what-happened-error')?.textContent).toContain('Describe what');
  });

  it('says how much too long a text is instead of cutting it', async () => {
    await write('😀'.repeat(20_003));
    await press('Continue');
    expect(page.querySelector('[role=alert]')?.textContent).toContain('remove: 3.');
  });

  it('moves focus to the heading and keeps the text when going back', async () => {
    await write('Bribes');
    await press('Continue');
    expect(document.activeElement?.textContent.trim()).toBe('Where and when did it happen?');
    await press('Back');
    expect(page.querySelector('textarea')?.value).toBe('Bribes');
  });

  it('sends the report once and shows the receipt code in groups', async () => {
    await goToReview();
    expect(page.textContent).toContain('Not given');
    await press('Send the report');
    page.querySelector('form')!.dispatchEvent(new Event('submit', { cancelable: true }));

    const request = http.expectOne(submitReport.PATH);
    expect(request.request.body).toEqual({
      whatHappened: 'Bribes',
      whereAndWhen: null,
      reporterIdentity: null,
    });
    request.flush({ receiptCode: 'ABCDEFGHJKMNPQRSTVWX' });
    await settle();
    expect(page.querySelector('[data-testid=receipt-code]')?.textContent).toBe(
      'ABCD-EFGH-JKMN-PQRS-TVWX',
    );
  });

  // JavaScript trims U+FEFF, but the server does not.
  it('shows and sends the report without surrounding whitespace, like the length check', async () => {
    await goToReview('\uFEFF \n' + 'a'.repeat(20_000) + '\n \uFEFF');
    expect(page.querySelector('dd span')?.textContent).toBe('a'.repeat(20_000));
    await press('Send the report');
    const request = http.expectOne(submitReport.PATH);
    expect(request.request.body).toMatchObject({ whatHappened: 'a'.repeat(20_000) });
    request.flush({ receiptCode: 'ABCDEFGHJKMNPQRSTVWX' });
    await settle();
  });

  it('counts the work as unsaved until the code has been saved', async () => {
    const instance = fixture.componentInstance;
    expect(instance.hasUnsavedWork()).toBe(false);
    await goToReview();
    expect(instance.hasUnsavedWork()).toBe(true);
    await press('Send the report');
    http.expectOne(submitReport.PATH).flush({ receiptCode: 'ABCDEFGHJKMNPQRSTVWX' });
    await settle();
    expect(instance.hasUnsavedWork()).toBe(true);
    page.querySelector<HTMLInputElement>('input[type=checkbox]')!.click();
    expect(instance.hasUnsavedWork()).toBe(false);
  });

  it.each([
    [503, 'service_unavailable', 'could not send'],
    [422, 'report_too_long', 'too long'],
    [429, undefined, 'Many reports'],
  ])('keeps the text when the answer is %i', async (status, code, message) => {
    await goToReview();
    await press('Send the report');
    http
      .expectOne(submitReport.PATH)
      .flush(code ? { status, code, title: '' } : null, { status, statusText: 'Error' });
    await settle();
    expect(page.querySelector('[role=alert]')?.textContent).toContain(message);
    expect(page.textContent).toContain('Bribes');
  });
});
