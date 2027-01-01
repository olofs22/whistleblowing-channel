import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { assignedCases, handlerCase, reply } from '../../api/functions';
import { AssignedCase, AssignedCaseList, StaffCase } from '../../api/models';
import { Dashboard } from './dashboard';

const DATES: AssignedCase = {
  id: '01234567-89ab-cdef-0123-456789abcdef',
  receivedOn: '2027-01-10',
  deadlines: {
    acknowledgement: { due: '2027-01-17', status: 'open' },
    feedback: { due: '2027-04-17', status: 'open' },
  },
};
const ACKNOWLEDGED: AssignedCase = {
  ...DATES,
  deadlines: {
    acknowledgement: { due: '2027-01-17', doneOn: '2027-01-20', status: 'met_late' },
    feedback: { due: '2027-04-17', status: 'overdue' },
  },
};
const OTHER: AssignedCase = { ...DATES, id: '11111111-89ab-cdef-0123-456789abcdef' };
const CASE: StaffCase = { dates: DATES, whatHappened: 'Bribes', messages: [] };
const LIST: AssignedCaseList = { cases: [DATES], damaged: [] };

describe('Dashboard', () => {
  async function load(list: AssignedCaseList) {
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
    http.expectOne(assignedCases.PATH).flush(list);
    await settle();
    return { http, fixture, page, settle };
  }

  async function openCase() {
    const context = await load(LIST);
    context.page.querySelector<HTMLButtonElement>('h3 button')!.click();
    context.http.expectOne(handlerCase.PATH).flush(CASE);
    await context.settle();
    const write = async (text: string) => {
      const field = context.page.querySelector('textarea')!;
      field.value = text;
      field.dispatchEvent(new Event('input'));
      await context.settle();
    };
    return { ...context, write };
  }

  // JavaScript trims U+FEFF, but the server does not.
  it('sends the reply without surrounding whitespace, like the length check', async () => {
    const { http, page, settle, write } = await openCase();
    await write('\uFEFF \n' + 'a'.repeat(5_000) + '\n \uFEFF');
    page.querySelector<HTMLButtonElement>('button[type=submit]')!.click();

    const request = http.expectOne(reply.PATH);
    expect(request.request.body).toEqual({
      id: DATES.id,
      kind: 'message',
      text: 'a'.repeat(5_000),
    });
    request.flush(null, { status: 503, statusText: 'Error' });
    await settle();
    http.verify();
  });

  describe('acknowledgement and feedback', () => {
    afterEach(() => vi.restoreAllMocks());

    async function chooseKind() {
      const context = await openCase();
      const { page, settle } = context;
      const choose = async (label: string) => {
        const labels = [...page.querySelectorAll('label')];
        labels
          .find((item) => item.textContent.includes(label))!
          .querySelector('input')!
          .click();
        await settle();
      };
      const send = async () => {
        page.querySelector<HTMLButtonElement>('button[type=submit]')!.click();
        await settle();
      };
      const field = () => page.querySelector('textarea')!;
      const checked = () =>
        page.querySelector('input[type=radio]:checked')!.closest('label')!.textContent.trim();
      return { ...context, choose, send, field, checked };
    }

    it('sends an acknowledgement only after the handler has confirmed it', async () => {
      const { http, page, settle, choose, send, field, checked } = await chooseKind();
      const confirm = vi.spyOn(window, 'confirm').mockReturnValue(false);
      await choose('Confirmation');
      expect(field().value).toContain('We have received your report.');
      await send();
      expect(confirm).toHaveBeenCalledOnce();
      http.expectNone(reply.PATH);

      confirm.mockReturnValue(true);
      await send();
      const request = http.expectOne(reply.PATH);
      expect(request.request.body).toEqual({
        id: DATES.id,
        kind: 'acknowledgement',
        text: field().value,
      });
      request.flush(null);
      await settle();
      http.expectOne(handlerCase.PATH).flush({ ...CASE, dates: ACKNOWLEDGED });
      await settle();
      expect(field().value).toBe('');
      expect(checked()).toBe('A message');
      expect(page.querySelector('form')!.textContent).not.toContain('Confirmation');
      expect(page.querySelector('dl')!.textContent).toMatch(
        /Receipt confirmed.*Jan 20, 2027.*Done late.*Give feedback by.*Overdue/s,
      );
    });

    it('sends feedback, and asks nothing before an ordinary message', async () => {
      const { http, page, settle, write, choose, send } = await chooseKind();
      const confirm = vi.spyOn(window, 'confirm').mockReturnValue(true);
      await write('We stopped the purchase.');
      await send();
      expect(confirm).not.toHaveBeenCalled();
      http.expectOne(reply.PATH).flush(null, { status: 503, statusText: 'Error' });
      await settle();

      await choose('Feedback');
      expect(page.textContent).toContain('Could not confirm delivery');
      await send();
      expect(confirm).toHaveBeenCalledOnce();
      const body = { id: DATES.id, kind: 'feedback', text: 'We stopped the purchase.' };
      expect(http.expectOne(reply.PATH).request.body).toEqual(body);
    });

    it('goes back to a message when a refresh shows that the receipt is confirmed', async () => {
      const { http, page, settle, choose, send, field, checked } = await chooseKind();
      vi.spyOn(window, 'confirm').mockReturnValue(true);
      await choose('Confirmation');
      await send();
      http.expectOne(reply.PATH).flush(null, { status: 503, statusText: 'Error' });
      await settle();
      expect(page.textContent).toContain('Could not confirm delivery');

      const buttons = [...page.querySelectorAll('button')];
      buttons.find((button) => button.textContent.trim() === 'Refresh')!.click();
      http.expectOne(handlerCase.PATH).flush({ ...CASE, dates: ACKNOWLEDGED });
      await settle();
      expect(checked()).toBe('A message');
      expect(field().value).toBe('');
      expect(page.textContent).not.toContain('Could not confirm delivery');
    });

    it('keeps what the handler wrote, and removes only the suggested text', async () => {
      const { write, choose, field } = await chooseKind();
      await choose('Confirmation');
      await choose('Feedback');
      expect(field().value).toBe('');
      await write('My own text');
      await choose('Confirmation');
      expect(field().value).toBe('My own text');
      await choose('A message');
      expect(field().value).toBe('My own text');
    });

    it('says that the receipt had already been confirmed, and keeps the text', async () => {
      const { http, page, settle, write, choose, send, field, checked } = await chooseKind();
      vi.spyOn(window, 'confirm').mockReturnValue(true);
      await write('My own text');
      await choose('Confirmation');
      await send();
      http.expectOne(reply.PATH).flush(null, { status: 409, statusText: 'Error' });
      await settle();
      http.expectOne(handlerCase.PATH).flush({ ...CASE, dates: ACKNOWLEDGED });
      await settle();
      expect(page.textContent).toContain('has already been confirmed');
      expect(field().value).toBe('My own text');
      expect(checked()).toBe('A message');
    });
  });

  for (const status of [0, 429, 503]) {
    it(`hides the case but keeps the unsent reply when a check fails with ${status}`, async () => {
      const { http, page, settle, write } = await openCase();
      await write('Unsent');
      const content = page.querySelector('textarea')!.closest('div[class*=border-t-2]')!;

      document.dispatchEvent(new Event('visibilitychange'));
      const check = http.expectOne(assignedCases.PATH);
      if (status) check.flush(null, { status, statusText: 'Error' });
      else check.error(new ProgressEvent('error'));
      await settle();
      expect(content.hasAttribute('hidden')).toBe(true);

      expect(page.querySelector('[role=alert]')!.textContent).toContain('unsent reply is kept');

      page.querySelector<HTMLButtonElement>('[role=alert] button')!.click();
      http.expectOne(assignedCases.PATH).flush(LIST);
      await settle();
      http.expectOne(handlerCase.PATH).flush(CASE);
      await settle();
      expect(content.hasAttribute('hidden')).toBe(false);
      expect(page.querySelector('[role=alert]')).toBeNull();
      expect(page.querySelector('textarea')!.value).toBe('Unsent');
      http.verify();
    });
  }

  it('says that the case may be out of date until it has been read again', async () => {
    const { http, page, settle, write } = await openCase();
    await write('Unsent');
    const refresh = async (status: number) => {
      const buttons = [...page.querySelectorAll('button')];
      buttons.find((button) => button.textContent.trim() === 'Refresh')!.click();
      const request = http.expectOne(handlerCase.PATH);
      if (status === 200) request.flush(CASE);
      else request.flush(null, { status, statusText: 'Error' });
      await settle();
    };
    await refresh(503);
    document.dispatchEvent(new Event('visibilitychange'));
    http.expectOne(assignedCases.PATH).flush(LIST);
    await settle();
    expect(page.querySelector('[role=alert]')!.textContent).toContain('out of date');
    expect(page.querySelector('textarea')!.value).toBe('Unsent');

    await refresh(200);
    expect(page.querySelector('[role=alert]')).toBeNull();
  });

  it('ignores the answer to an older check', async () => {
    const { http, page, settle } = await openCase();
    const content = page.querySelector('textarea')!.closest('div[class*=border-t-2]')!;
    document.dispatchEvent(new Event('visibilitychange'));
    document.dispatchEvent(new Event('visibilitychange'));
    const [older, newer] = http.match(assignedCases.PATH);
    older.flush(LIST);
    await settle();
    expect(content.hasAttribute('hidden')).toBe(true);
    newer.flush(LIST);
    await settle();
    expect(content.hasAttribute('hidden')).toBe(false);
  });

  it('hides the case when a check fails, although a newer check still waits', async () => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
    try {
      const { http, page, settle } = await openCase();
      const content = page.querySelector('textarea')!.closest('div[class*=border-t-2]')!;
      vi.advanceTimersByTime(60_000);
      const [older, newer] = http.match(assignedCases.PATH);
      older.flush(null, { status: 504, statusText: 'Error' });
      await settle();
      expect(content.hasAttribute('hidden')).toBe(true);
      newer.flush(LIST);
      await settle();
      expect(content.hasAttribute('hidden')).toBe(false);
    } finally {
      vi.useRealTimers();
    }
  });

  it('can check again while a reply still waits for an answer', async () => {
    const { http, page, settle, write } = await openCase();
    await write('Unsent');
    page.querySelector<HTMLButtonElement>('button[type=submit]')!.click();
    const sending = http.expectOne(reply.PATH);
    document.dispatchEvent(new Event('visibilitychange'));
    http.expectOne(assignedCases.PATH).flush(null, { status: 503, statusText: 'Error' });
    await settle();
    page.querySelector<HTMLButtonElement>('[role=alert] button')!.click();
    http.expectOne(assignedCases.PATH).flush({ cases: [OTHER], damaged: [] });
    await settle();
    sending.flush(null);
    await settle();

    page.querySelector<HTMLButtonElement>('h3 button')!.click();
    http.expectOne(handlerCase.PATH).flush({ ...CASE, dates: OTHER });
    await settle();
    expect(page.querySelector('textarea')!.value).toBe('');
    expect(page.textContent).not.toContain('Reply sent.');
  });

  it('does not open a case that was removed while it was loading', async () => {
    const { http, page, settle } = await load(LIST);
    page.querySelector<HTMLButtonElement>('h3 button')!.click();
    const opening = http.expectOne(handlerCase.PATH);
    document.dispatchEvent(new Event('visibilitychange'));
    http.expectOne(assignedCases.PATH).flush({ cases: [], damaged: [] });
    await settle();
    opening.flush(CASE);
    await settle();
    expect(page.textContent).not.toContain('Bribes');
  });

  it('moves focus to the new button when a retry fails again', async () => {
    const { http, page, settle } = await openCase();
    const retryButton = () => page.querySelector<HTMLButtonElement>('[role=alert] button')!;
    const fail = async () => {
      http.expectOne(assignedCases.PATH).flush(null, { status: 503, statusText: 'Error' });
      await settle();
    };
    document.dispatchEvent(new Event('visibilitychange'));
    await fail();
    const first = retryButton();
    first.focus();
    first.click();
    await settle();
    await fail();
    expect(retryButton()).not.toBe(first);
    expect(document.activeElement).toBe(retryButton());

    // A newer check fails first, and the late answer must not leave the focus nowhere.
    retryButton().click();
    await settle();
    const late = http.expectOne(assignedCases.PATH);
    document.dispatchEvent(new Event('visibilitychange'));
    await fail();
    expect(document.activeElement).toBe(document.body);
    late.flush(LIST);
    await settle();
    expect(document.activeElement).toBe(retryButton());
  });

  it('does not reload the case or move focus when a retry is answered late', async () => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
    try {
      const { http, page, settle } = await openCase();
      document.dispatchEvent(new Event('visibilitychange'));
      http.expectOne(assignedCases.PATH).flush(null, { status: 503, statusText: 'Error' });
      await settle();
      page.querySelector<HTMLButtonElement>('[role=alert] button')!.click();
      const late = http.expectOne(assignedCases.PATH);
      vi.advanceTimersByTime(30_000);
      http.expectOne(assignedCases.PATH).flush(LIST);
      await settle();
      const field = page.querySelector('textarea')!;
      field.focus();
      late.flush(LIST);
      await settle();
      http.expectNone(handlerCase.PATH);
      expect(document.activeElement).toBe(field);
    } finally {
      vi.useRealTimers();
    }
  });

  it('forgets the case and the reply when the session or the assignment has ended', async () => {
    const { http, fixture, page, settle, write } = await openCase();
    await write('Unsent');
    document.dispatchEvent(new Event('visibilitychange'));
    http.expectOne(assignedCases.PATH).flush({ cases: [], damaged: [] });
    await settle();
    expect(page.textContent).not.toContain('Bribes');
    expect(fixture.componentInstance.draft()).toBe('');

    let ended = false;
    fixture.componentInstance.sessionEnded.subscribe(() => (ended = true));
    document.dispatchEvent(new Event('visibilitychange'));
    http.expectOne(assignedCases.PATH).flush(null, { status: 401, statusText: 'Error' });
    await settle();
    expect(ended).toBe(true);
  });

  it('shows a damaged case next to the others, and never as an empty list', async () => {
    const damaged = ['fedcba98-7654-3210-fedc-ba9876543210'];
    const { http, page, settle } = await load({ cases: [DATES], damaged });
    expect(page.textContent).toContain('fedcba98');
    expect(page.querySelectorAll('h3 button').length).toBe(1);

    document.dispatchEvent(new Event('visibilitychange'));
    http.expectOne(assignedCases.PATH).flush({ cases: [], damaged });
    await settle();
    expect(page.textContent).not.toContain('No cases are assigned');
  });
});
