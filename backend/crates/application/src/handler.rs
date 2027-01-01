//! Staff access is independent of the reporter's receipt code (ADR 0006).

use std::future::Future;

use chrono::NaiveDate;
use domain::{deadlines, message::MessageText, report::Report};
use uuid::Uuid;

use crate::{follow_up::Message, ports::PortError};

/// Digest of an opaque session token. Never accept this digest from a client.
pub struct SessionHash(pub [u8; 32]);

pub struct HandlerCase {
    pub report: Report,
    pub messages: Vec<Message>,
    pub received_on: NaiveDate,
    pub acknowledgement_due: NaiveDate,
    pub feedback_due: NaiveDate,
}

/// The cases assigned to a handler.
pub struct AssignedCases {
    /// Oldest first.
    pub readable: Vec<(Uuid, NaiveDate)>,
    /// Cases that failed the integrity check. They have no date, because a changed date gives a false deadline.
    pub damaged: Vec<(Uuid, PortError)>,
}

pub trait HandlerCases: Send + Sync {
    /// Checks the integrity of every date. A damaged case must not hide the others.
    fn assigned(
        &self,
        session: &SessionHash,
    ) -> impl Future<Output = Result<AssignedCases, PortError>> + Send;

    fn reply(
        &self,
        session: &SessionHash,
        case_id: Uuid,
        text: MessageText,
        today: NaiveDate,
    ) -> impl Future<Output = Result<bool, PortError>> + Send;

    /// Check the live session and assignment together on every read.
    /// A denied read and an unknown case both return None.
    fn read_case(
        &self,
        session: &SessionHash,
        case_id: Uuid,
    ) -> impl Future<Output = Result<Option<HandlerCase>, PortError>> + Send;
}

/// Facts from the same database snapshot as the requested report.
pub struct CaseAccess {
    pub is_handler: bool,
    pub actor: Uuid,
    pub assigned_to: Uuid,
    pub assigned_case: Uuid,
}

impl CaseAccess {
    pub fn allows(&self, requested_case: Uuid) -> bool {
        self.is_handler && self.actor == self.assigned_to && self.assigned_case == requested_case
    }

    /// The callback verifies the received date and decrypts the report.
    pub fn open<T>(
        self,
        requested_case: Uuid,
        decrypt: impl FnOnce() -> Result<(NaiveDate, Report, T), PortError>,
    ) -> Result<Option<(HandlerCase, T)>, PortError> {
        if !self.allows(requested_case) {
            return Ok(None);
        }
        let (received_on, report, key) = decrypt()?;
        Ok(Some((
            HandlerCase {
                report,
                messages: Vec::new(),
                received_on,
                acknowledgement_due: deadlines::acknowledgement_due(received_on),
                feedback_due: deadlines::feedback_due(received_on, None),
            },
            key,
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denied_reads_never_decrypt() {
        let actor = Uuid::from_u128(1);
        let case_id = Uuid::from_u128(2);
        let other = Uuid::from_u128(3);
        for (is_handler, assigned_to, assigned_case) in [
            (false, actor, case_id),
            (true, other, case_id),
            (true, actor, other),
        ] {
            let access = CaseAccess {
                is_handler,
                actor,
                assigned_to,
                assigned_case,
            };
            assert!(
                access
                    .open::<()>(case_id, || panic!("unexpected decryption"))
                    .unwrap()
                    .is_none()
            );
        }
    }
}
