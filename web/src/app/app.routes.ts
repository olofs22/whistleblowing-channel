import { Routes } from '@angular/router';

export const routes: Routes = [
  {
    path: '',
    pathMatch: 'full',
    title: $localize`:@@home.pageTitle:Start – Whistleblowing channel`,
    loadComponent: () => import('./features/home/home').then((m) => m.Home),
  },
  {
    path: '**',
    title: $localize`:@@notFound.pageTitle:Page not found – Whistleblowing channel`,
    loadComponent: () => import('./core/not-found').then((m) => m.NotFound),
  },
];
