import { Routes } from '@angular/router';
import { unsavedWorkGuard } from './core/unsaved-work.guard';

export const routes: Routes = [
  {
    path: '',
    pathMatch: 'full',
    title: $localize`:@@home.pageTitle:Start – Whistleblowing channel`,
    loadComponent: () => import('./features/home/home').then((m) => m.Home),
  },
  {
    path: 'report',
    title: $localize`:@@report.pageTitle:Submit a report – Whistleblowing channel`,
    canDeactivate: [unsavedWorkGuard],
    loadComponent: () => import('./features/report/report-page').then((m) => m.ReportPage),
  },
  {
    path: 'follow-up',
    title: $localize`:@@followUp.pageTitle:Follow your case – Whistleblowing channel`,
    canDeactivate: [unsavedWorkGuard],
    loadComponent: () => import('./features/follow-up/follow-up-page').then((m) => m.FollowUpPage),
  },
  {
    path: 'staff',
    canDeactivate: [unsavedWorkGuard],
    title: $localize`:@@staff.pageTitle:Case handler sign-in – Whistleblowing channel`,
    loadComponent: () => import('./features/staff/staff-page').then((m) => m.StaffPage),
  },
  {
    path: '**',
    title: $localize`:@@notFound.pageTitle:Page not found – Whistleblowing channel`,
    loadComponent: () => import('./core/not-found').then((m) => m.NotFound),
  },
];
