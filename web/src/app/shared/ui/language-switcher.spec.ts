import { Component, LOCALE_ID } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { Router, provideRouter } from '@angular/router';
import { LanguageSwitcher } from './language-switcher';

@Component({ template: '' })
class EmptyPage {}

describe('LanguageSwitcher', () => {
  async function render(locale: string, url: string): Promise<HTMLAnchorElement[]> {
    TestBed.configureTestingModule({
      providers: [
        provideRouter([{ path: '**', component: EmptyPage }]),
        { provide: LOCALE_ID, useValue: locale },
      ],
    });
    const fixture = TestBed.createComponent(LanguageSwitcher);
    await TestBed.inject(Router).navigateByUrl(url);
    await fixture.whenStable();
    return Array.from((fixture.nativeElement as HTMLElement).querySelectorAll('a'));
  }

  it('links to the current page in every language', async () => {
    const links = await render('en', '/some/page');
    expect(links.map((link) => link.getAttribute('href'))).toEqual([
      '/en/some/page',
      '/sv/some/page',
    ]);
  });

  it('names each language in that language', async () => {
    const links = await render('en', '/');
    expect(links.map((link) => [link.lang, link.textContent?.trim().toLowerCase()])).toEqual([
      ['en', 'english'],
      ['sv', 'svenska'],
    ]);
  });

  it('marks the active language', async () => {
    const links = await render('sv', '/');
    expect(links.map((link) => link.getAttribute('aria-current'))).toEqual([null, 'true']);
  });
});
