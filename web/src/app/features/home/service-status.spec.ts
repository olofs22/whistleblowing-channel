import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { ComponentFixture, TestBed } from '@angular/core/testing';
import { getReadiness } from '../../api/functions';
import { ServiceStatus } from './service-status';

describe('ServiceStatus', () => {
  let fixture: ComponentFixture<ServiceStatus>;
  let http: HttpTestingController;

  const text = () => (fixture.nativeElement as HTMLElement).textContent;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    http = TestBed.inject(HttpTestingController);
    fixture = TestBed.createComponent(ServiceStatus);
    fixture.detectChanges();
  });

  afterEach(() => http.verify());

  it('says that it is checking until the API answers', async () => {
    expect(text()).toContain('Checking the service');
    http.expectOne(getReadiness.PATH).flush({ status: 'ok' });
    await fixture.whenStable();
    expect(text()).toContain('The service is working');
  });

  it('says when the service is unavailable', async () => {
    http
      .expectOne(getReadiness.PATH)
      .flush(
        { status: 503, code: 'service_unavailable', title: 'Service unavailable' },
        { status: 503, statusText: 'Service Unavailable' },
      );
    await fixture.whenStable();
    expect(text()).toContain('The service is not available right now');
  });
});
