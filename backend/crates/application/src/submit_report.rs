use std::future::Future;

use chrono::NaiveDate;
use domain::{receipt_code::ReceiptCode, report::Report};

use crate::ports::{Clock, PortError, ReceiptCodeHash, ReceiptCodes};

pub struct NewCase {
    /// Only the date is kept. An exact time could help identify the reporter.
    pub received_on: NaiveDate,
    pub receipt_code_hash: ReceiptCodeHash,
    pub report: Report,
}

pub trait CaseStore: Send + Sync {
    /// Implementations must encrypt the report before it leaves the process (ADR 0004).
    fn create(&self, case: NewCase) -> impl Future<Output = Result<(), PortError>> + Send;
}

pub struct SubmitReport<S, R, C> {
    store: S,
    codes: R,
    clock: C,
}

impl<S: CaseStore, R: ReceiptCodes, C: Clock> SubmitReport<S, R, C> {
    pub fn new(store: S, codes: R, clock: C) -> Self {
        Self {
            store,
            codes,
            clock,
        }
    }

    /// Returns the receipt code, which cannot be recovered later.
    pub async fn run(&self, report: Report) -> Result<ReceiptCode, PortError> {
        let code = self.codes.generate()?;
        self.store
            .create(NewCase {
                received_on: self.clock.today(),
                receipt_code_hash: self.codes.hash(&code),
                report,
            })
            .await?;
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    struct FixedClock;
    impl Clock for FixedClock {
        fn today(&self) -> NaiveDate {
            "2027-01-10".parse().unwrap()
        }
    }

    struct FixedCodes;
    impl ReceiptCodes for FixedCodes {
        fn generate(&self) -> Result<ReceiptCode, PortError> {
            Ok(ReceiptCode::from_random([1; 20]))
        }
        fn hash(&self, _: &ReceiptCode) -> ReceiptCodeHash {
            ReceiptCodeHash([7; 32])
        }
    }

    #[derive(Default)]
    struct FakeStore {
        cases: Mutex<Vec<NewCase>>,
        broken: bool,
    }
    impl CaseStore for &FakeStore {
        async fn create(&self, case: NewCase) -> Result<(), PortError> {
            if self.broken {
                return Err(PortError::new("broken"));
            }
            self.cases.lock().unwrap().push(case);
            Ok(())
        }
    }

    #[tokio::test]
    async fn stores_the_case_and_returns_the_code() {
        let store = FakeStore::default();
        let report = Report::new("text", None, None).unwrap();
        let code = SubmitReport::new(&store, FixedCodes, FixedClock)
            .run(report.clone())
            .await
            .unwrap();

        assert_eq!(code.as_str(), "1".repeat(20));
        let cases = store.cases.lock().unwrap();
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].received_on, FixedClock.today());
        assert!(cases[0].receipt_code_hash == ReceiptCodeHash([7; 32]));
        assert_eq!(cases[0].report, report);
    }

    #[tokio::test]
    async fn gives_no_code_when_the_case_was_not_stored() {
        let store = FakeStore {
            broken: true,
            ..FakeStore::default()
        };
        let report = Report::new("text", None, None).unwrap();
        let result = SubmitReport::new(&store, FixedCodes, FixedClock)
            .run(report)
            .await;
        assert!(result.is_err());
    }
}
