//! Staff access is independent of the reporter's receipt code (ADR 0006).

use std::future::Future;

use chrono::NaiveDate;
use domain::{deadlines, report::Report};
use uuid::Uuid;

use crate::ports::PortError;

/// Digest of an opaque session token. Never accept this digest from a client.
pub struct SessionHash(pub [u8; 32]);

pub struct HandlerCase {
    pub report: Report,
    pub received_on: NaiveDate,
    pub acknowledgement_due: NaiveDate,
    pub feedback_due: NaiveDate,
}

pub trait HandlerCases: Send + Sync {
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
    /// The callback verifies the received date and decrypts the report.
    pub fn open(
        self,
        requested_case: Uuid,
        decrypt: impl FnOnce() -> Result<(NaiveDate, Report), PortError>,
    ) -> Result<Option<HandlerCase>, PortError> {
        if !self.is_handler
            || self.actor != self.assigned_to
            || self.assigned_case != requested_case
        {
            return Ok(None);
        }
        let (received_on, report) = decrypt()?;
        Ok(Some(HandlerCase {
            report,
            received_on,
            acknowledgement_due: deadlines::acknowledgement_due(received_on),
            feedback_due: deadlines::feedback_due(received_on, None),
        }))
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
                    .open(case_id, || panic!("unexpected decryption"))
                    .unwrap()
                    .is_none()
            );
        }
    }
}
