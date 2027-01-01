use std::future::Future;

use chrono::NaiveDate;
use domain::{
    deadlines::{acknowledgement_due, feedback_due},
    message::{Author, MessageText},
    receipt_code::ReceiptCode,
};
use thiserror::Error;

use crate::ports::{Clock, PortError, ReceiptCodeHash, ReceiptCodes};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub author: Author,
    pub sent_on: NaiveDate,
    pub text: MessageText,
}

pub struct StoredCase {
    pub received_on: NaiveDate,
    /// Oldest first.
    pub messages: Vec<Message>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddedMessage {
    Added,
    CaseNotFound,
    /// The reporter has sent as many messages as a case can hold.
    CaseFull,
}

/// What a reporter can do with a receipt code.
pub trait ReporterCases: Send + Sync {
    fn find(
        &self,
        code: ReceiptCodeHash,
    ) -> impl Future<Output = Result<Option<StoredCase>, PortError>> + Send;

    /// Must keep to `MAX_REPORTER_MESSAGES`, also for simultaneous messages, and encrypt the text before it leaves the process (ADR 0004).
    fn add_message(
        &self,
        code: ReceiptCodeHash,
        message: Message,
    ) -> impl Future<Output = Result<AddedMessage, PortError>> + Send;
}

/// Leaves out the report itself, so that a stolen code does not reveal it.
pub struct CaseView {
    pub received_on: NaiveDate,
    pub acknowledgement_due: NaiveDate,
    pub feedback_due: NaiveDate,
    pub messages: Vec<Message>,
}

#[derive(Debug, Error)]
pub enum FollowUpError {
    /// Also used for texts that cannot be codes, so that the answer says nothing about the format.
    #[error("no case has this receipt code")]
    CaseNotFound,
    #[error("the case cannot hold more messages from the reporter")]
    CaseFull,
    #[error(transparent)]
    Port(#[from] PortError),
}

pub struct FollowUp<S, R, C> {
    cases: S,
    codes: R,
    clock: C,
}

impl<S: ReporterCases, R: ReceiptCodes, C: Clock> FollowUp<S, R, C> {
    pub fn new(cases: S, codes: R, clock: C) -> Self {
        Self {
            cases,
            codes,
            clock,
        }
    }

    pub async fn view(&self, code: &str) -> Result<CaseView, FollowUpError> {
        let case = self
            .cases
            .find(self.hash(code)?)
            .await?
            .ok_or(FollowUpError::CaseNotFound)?;
        Ok(CaseView {
            received_on: case.received_on,
            acknowledgement_due: acknowledgement_due(case.received_on),
            // Acknowledgements arrive with the case handler view, so the latest possible date is shown.
            feedback_due: feedback_due(case.received_on, None),
            messages: case.messages,
        })
    }

    pub async fn send(&self, code: &str, text: MessageText) -> Result<(), FollowUpError> {
        let message = Message {
            author: Author::Reporter,
            sent_on: self.clock.today(),
            text,
        };
        match self.cases.add_message(self.hash(code)?, message).await? {
            AddedMessage::Added => Ok(()),
            AddedMessage::CaseNotFound => Err(FollowUpError::CaseNotFound),
            AddedMessage::CaseFull => Err(FollowUpError::CaseFull),
        }
    }

    fn hash(&self, code: &str) -> Result<ReceiptCodeHash, FollowUpError> {
        ReceiptCode::parse(code)
            .map(|code| self.codes.hash(&code))
            .ok_or(FollowUpError::CaseNotFound)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    const CODE: &str = "1111-1111-1111-1111-1111";
    const OTHER_CODE: &str = "2222-2222-2222-2222-2222";

    fn date(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    struct FixedClock;
    impl Clock for FixedClock {
        fn today(&self) -> NaiveDate {
            date("2027-01-15")
        }
    }

    struct FirstByte;
    impl ReceiptCodes for FirstByte {
        fn generate(&self) -> Result<ReceiptCode, PortError> {
            Err(PortError::new("not used"))
        }
        fn hash(&self, code: &ReceiptCode) -> ReceiptCodeHash {
            ReceiptCodeHash([code.as_str().as_bytes()[0]; 32])
        }
    }

    /// Holds one case, with the code `CODE`.
    #[derive(Default)]
    struct FakeCases(Mutex<Vec<Message>>);
    impl ReporterCases for &FakeCases {
        async fn find(&self, code: ReceiptCodeHash) -> Result<Option<StoredCase>, PortError> {
            Ok((code.0[0] == b'1').then(|| StoredCase {
                received_on: date("2027-01-10"),
                messages: self.0.lock().unwrap().clone(),
            }))
        }
        async fn add_message(
            &self,
            code: ReceiptCodeHash,
            message: Message,
        ) -> Result<AddedMessage, PortError> {
            if code.0[0] != b'1' {
                return Ok(AddedMessage::CaseNotFound);
            }
            self.0.lock().unwrap().push(message);
            Ok(AddedMessage::Added)
        }
    }

    #[tokio::test]
    async fn shows_the_deadlines_and_messages() {
        let cases = FakeCases::default();
        let follow_up = FollowUp::new(&cases, FirstByte, FixedClock);
        let text = MessageText::new("More details").unwrap();
        follow_up.send(CODE, text.clone()).await.unwrap();

        let view = follow_up.view(CODE).await.unwrap();
        assert_eq!(view.received_on, date("2027-01-10"));
        assert_eq!(view.acknowledgement_due, date("2027-01-17"));
        assert_eq!(view.feedback_due, date("2027-04-17"));
        assert_eq!(
            view.messages,
            [Message {
                author: Author::Reporter,
                sent_on: date("2027-01-15"),
                text
            }]
        );
    }

    #[tokio::test]
    async fn unknown_and_malformed_codes_get_the_same_answer() {
        let cases = FakeCases::default();
        let follow_up = FollowUp::new(&cases, FirstByte, FixedClock);
        for code in [OTHER_CODE, "nonsense", ""] {
            assert!(matches!(
                follow_up.view(code).await,
                Err(FollowUpError::CaseNotFound)
            ));
            let text = MessageText::new("Hi").unwrap();
            assert!(matches!(
                follow_up.send(code, text).await,
                Err(FollowUpError::CaseNotFound)
            ));
        }
        assert!(cases.0.lock().unwrap().is_empty());
    }
}
