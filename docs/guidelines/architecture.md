# Architecture guidelines

## Structure

    backend/crates/
      domain/          entities, state machine, deadlines
      application/     use cases and ports (traits)
      infrastructure/  SQLx, encryption, clock (planned: file storage)
      api/             Axum routes, DTOs, problem+json (planned: auth)
    web/src/
      locale/          translations (XLIFF)
      app/
        api/           generated client (never edited)
        core/          site header, not found page, guards (planned: auth, interceptors)
        shared/ui/     presentational components with no domain knowledge
        features/
          home/        public: start page
          report/      public: submit a report
          follow-up/   public: follow up with a receipt code
          cases/       case handlers (planned)

## Rules
1. `domain` does not depend on axum, sqlx or tokio.
2. A use case is one struct or function in `application`. HTTP handlers only translate to and from HTTP.
3. DTOs, domain objects and database rows are separate types.
4. Time comes from a `Clock` port, so deadlines can be tested.
5. A feature never imports another feature. Shared code moves to `shared` or `core`.
6. Authorization is checked in `application`, not only in a route or guard.
7. The backend returns codes, not user-facing text.

## Example: port and use case

```rust
use std::future::Future;

// Explicit `Send` futures, so use cases can run in Axum handlers.
pub trait CaseRepository: Send + Sync {
    fn get(&self, id: CaseId) -> impl Future<Output = Result<Option<Case>, RepoError>> + Send;
    fn save(&self, case: &Case) -> impl Future<Output = Result<(), RepoError>> + Send;
}

pub struct AcknowledgeCase<R, C> {
    repo: R,
    clock: C,
}

impl<R: CaseRepository, C: Clock> AcknowledgeCase<R, C> {
    pub async fn run(&self, id: CaseId, actor: &CaseHandler) -> Result<(), AppError> {
        let mut case = self.repo.get(id).await?.ok_or(AppError::CaseNotFound)?;
        // Same answer as "does not exist", so the case's existence is not revealed.
        if !case.is_assigned_to(actor) {
            return Err(AppError::CaseNotFound);
        }
        case.acknowledge(self.clock.today())?;
        self.repo.save(&case).await?;
        Ok(())
    }
}
```

## Test strategy
- `domain`: unit tests, including month ends and leap years.
- `application`: fake ports.
- `infrastructure` and `api`: integration tests against a real PostgreSQL.
- Frontend: component tests, plus a few end-to-end flows in Playwright with axe accessibility checks in both languages.
- Whole environment: `scripts/smoke.sh` checks Docker Compose when the database or the API is down, and that logs do not
  identify visitors.
