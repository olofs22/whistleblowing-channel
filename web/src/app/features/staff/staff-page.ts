import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  inject,
  signal,
  viewChild,
} from '@angular/core';
import { Dashboard } from './dashboard';
import { HttpErrorResponse } from '@angular/common/http';
import { Api } from '../../api/api';
import { finish, logout, session, start } from '../../api/functions';
import { Button } from '../../shared/ui/button';
import { Page } from '../../shared/ui/page';
import { Title } from '../../shared/ui/title';

@Component({
  selector: 'app-staff-page',
  imports: [Button, Page, Title, Dashboard],
  host: { '(window:beforeunload)': 'warn($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <ui-page>
      @if (signedIn()) {
        <div class="flex flex-wrap items-center justify-between gap-4">
          <div>
            <h1 uiTitle i18n="@@desk.title">Case dashboard</h1>
            <p class="mt-2 text-base" i18n="@@staff.signedIn">
              Sign out before leaving this device.
            </p>
          </div>
          <button uiButton [disabled]="busy()" (click)="signOut()" i18n="@@staff.out">
            Sign out
          </button>
        </div>
        <app-dashboard (sessionEnded)="endSession()" />
      } @else if (ready()) {
        <h1 uiTitle i18n="@@staff.title">Case handler sign-in</h1>
        <p class="mt-4" i18n="@@staff.description">
          Use your staff account ID and passkey. If this is your first visit, have your invitation
          ready.
        </p>
        <form class="mt-8" (submit)="$event.preventDefault(); authenticate(account, invitation)">
          <label class="block font-bold" for="account" i18n="@@staff.account"
            >Staff account ID</label
          >
          <input
            #account
            id="account"
            autocomplete="username"
            required
            maxlength="36"
            spellcheck="false"
            class="mt-2 block w-full rounded-xl border-2 border-ink-soft p-3"
          />
          <label class="mt-6 flex items-center gap-3">
            <input
              type="checkbox"
              class="size-5"
              [checked]="enrolling()"
              [disabled]="busy()"
              (change)="enrolling.set(!enrolling()); invitation.value = ''; error.set('')"
            />
            <span i18n="@@staff.first">Create my first passkey</span>
          </label>
          <div [hidden]="!enrolling()" class="mt-5">
            <p class="mb-5" i18n="@@staff.noUsb">
              You do not need a USB key. You can usually save the passkey on this device, for
              example with Windows Hello, or on your phone. If your browser asks for a USB key, look
              for another choice there.
            </p>
            <label class="font-bold" for="invitation" i18n="@@staff.invite"
              >One-time invitation</label
            >
            <input
              #invitation
              id="invitation"
              type="password"
              autocomplete="off"
              [required]="enrolling()"
              maxlength="64"
              class="mt-2 block w-full rounded-xl border-2 border-ink-soft p-3"
            />
          </div>
          <button uiButton class="mt-8" type="submit" [disabled]="busy()">
            @if (enrolling()) {
              <span i18n="@@staff.create">Create passkey and sign in</span>
            } @else {
              <span i18n="@@staff.in">Sign in with a passkey</span>
            }
          </button>
        </form>
      }
      @if (busy()) {
        <p role="status" class="mt-4" i18n="@@staff.wait">Please wait…</p>
      }
      @if (error()) {
        <p role="alert" class="mt-4 rounded-lg bg-danger-100 p-4 text-danger-800">{{ error() }}</p>
      }
    </ui-page>
  `,
})
export class StaffPage {
  private readonly dashboard = viewChild(Dashboard);
  hasUnsavedWork() {
    return !!this.dashboard()?.draft();
  }
  protected warn(event: BeforeUnloadEvent) {
    if (this.hasUnsavedWork()) {
      event.preventDefault();
      event.returnValue = true;
    }
  }
  protected endSession() {
    this.signedIn.set(false);
    this.enrolling.set(false);
    this.error.set($localize`:@@desk.expired:Your session ended. Sign in again.`);
  }
  private readonly api = inject(Api);
  private readonly abort = new AbortController();
  protected readonly ready = signal(false);
  protected readonly enrolling = signal(false);
  protected readonly signedIn = signal(false);
  protected readonly busy = signal(true);
  protected readonly error = signal('');

  constructor() {
    inject(DestroyRef).onDestroy(() => this.abort.abort());
    void this.checkSession();
  }

  private async checkSession() {
    try {
      await this.api.invoke(session);
      this.signedIn.set(true);
    } catch (e) {
      if (!(e instanceof HttpErrorResponse && e.status === 401)) {
        this.error.set(
          $localize`:@@staff.unavailable:Could not check your session. Reload the page to try again.`,
        );
      }
    } finally {
      this.busy.set(false);
      this.ready.set(true);
    }
  }

  protected async authenticate(account: HTMLInputElement, invitation: HTMLInputElement) {
    if (this.busy()) return;
    this.busy.set(true);
    this.error.set('');
    const enroll = this.enrolling();
    const body = {
      account: account.value.trim(),
      invitation: enroll ? invitation.value.trim() : undefined,
    };
    invitation.value = '';
    try {
      const options = (await this.api.invoke(start, { body })) as {
        publicKey: PublicKeyCredentialCreationOptionsJSON | PublicKeyCredentialRequestOptionsJSON;
      };
      const signal = this.abort.signal;
      const credential = enroll
        ? await navigator.credentials.create({
            signal,
            publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(
              options.publicKey as PublicKeyCredentialCreationOptionsJSON,
            ),
          })
        : await navigator.credentials.get({
            signal,
            publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(options.publicKey),
          });
      if (!(credential instanceof PublicKeyCredential) || signal.aborted) return;
      await this.api.invoke(finish, { body: credential.toJSON() });
      await this.api.invoke(session);
      this.signedIn.set(true);
    } catch (e) {
      const rejected = !(e instanceof HttpErrorResponse) || [400, 401].includes(e.status);
      this.error.set(
        rejected
          ? $localize`:@@staff.failed:Sign-in failed. Check your details and try again in a browser that supports passkeys.`
          : $localize`:@@staff.unreachable:The service is not available right now. Try again in a moment.`,
      );
    } finally {
      this.busy.set(false);
    }
  }

  protected async signOut() {
    if (
      this.hasUnsavedWork() &&
      !window.confirm($localize`:@@desk.discard:Discard the unsent reply?`)
    )
      return;
    this.busy.set(true);
    this.error.set('');
    try {
      await this.api.invoke(logout);
      this.signedIn.set(false);
      this.enrolling.set(false);
    } catch {
      this.error.set(
        $localize`:@@staff.logoutFailed:Sign-out failed. Try again before leaving this device.`,
      );
    } finally {
      this.busy.set(false);
    }
  }
}
