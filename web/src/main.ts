import { bootstrapApplication } from '@angular/platform-browser';
import { appConfig } from './app/app.config';
import { App } from './app/app';
import { forgetPageOnLeave } from './app/core/forget-page-on-leave';

forgetPageOnLeave();

bootstrapApplication(App, appConfig).catch((err) => console.error(err));
