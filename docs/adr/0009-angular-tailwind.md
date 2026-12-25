# 0009 Angular and Tailwind with our own UI components

Status: Accepted · 2026-12-25

## Context
The interface should be clean, accessible and recognizably ours, with few dependencies.

## Decision
Angular 22 with standalone components, signals and lazy loading per feature. Tailwind 4 with tokens in `@theme`.
A small component library of our own in `shared/ui`, using Angular CDK for focus handling, dialogs and overlays.
No third-party scripts, fonts or analytics from external domains.

## Alternatives
Angular Material (harder to give its own look) or a full Tailwind component library (more dependencies).

## Consequences
We are responsible for the accessibility of the components.
