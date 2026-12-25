import { Routes } from '@angular/router';
import { unsavedWorkGuard } from './features/report/unsaved-work.guard';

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
    path: '**',
    title: $localize`:@@notFound.pageTitle:Page not found – Whistleblowing channel`,
    loadComponent: () => import('./core/not-found').then((m) => m.NotFound),
  },
];
