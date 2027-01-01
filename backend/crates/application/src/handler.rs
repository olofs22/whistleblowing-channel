//! Staff access is independent of the reporter's receipt code (ADR 0006).

use std::future::Future;

use chrono::NaiveDate;
use domain::{
    deadlines::{CaseDates, CaseDeadlines},
    message::{MessageKind, MessageText},
    report::Report,
};
use uuid::Uuid;

use crate::{
    follow_up::{AddedMessage, Message},
    ports::PortError,
};

/// Digest of an opaque session token. Never accept this digest from a client.
pub struct SessionHash(pub [u8; 32]);

pub struct HandlerCase {
    pub report: Report,
    pub messages: Vec<Message>,
    pub dates: CaseDates,
}

/// The cases assigned to a handler.
pub struct AssignedCases {
    pub readable: Vec<(Uuid, CaseDates)>,
    /// Cases that failed the integrity check. They have no date, because a changed date gives a false deadline.
    pub damaged: Vec<(Uuid, PortError)>,
}

/// The nearest open deadline first, and cases without one last. Within the same day, the oldest case first.
pub fn by_deadline(
    cases: Vec<(Uuid, CaseDates)>,
    today: NaiveDate,
) -> Vec<(Uuid, CaseDates, CaseDeadlines)> {
    let mut cases: Vec<_> = cases
        .into_iter()
        .map(|(id, dates)| (id, dates, dates.deadlines(today)))
        .collect();
    cases.sort_by_key(|(id, dates, deadlines)| {
        let next = deadlines.next_due();
        (next.is_none(), next, dates.received, *id)
    });
    cases
}

pub trait HandlerCases: Send + Sync {
    /// Checks the integrity of every date, and of the messages, which decide the deadlines. A damaged case must not hide the others.
    fn assigned(
        &self,
        session: &SessionHash,
    ) -> impl Future<Output = Result<AssignedCases, PortError>> + Send;

    /// A denied reply and an unknown case both return `CaseNotFound`. Must allow one acknowledgement at most, also for
    /// simultaneous replies.
    fn reply(
        &self,
        session: &SessionHash,
        case_id: Uuid,
        kind: MessageKind,
        text: MessageText,
        today: NaiveDate,
    ) -> impl Future<Output = Result<AddedMessage, PortError>> + Send;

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
        decrypt: impl FnOnce() -> Result<T, PortError>,
    ) -> Result<Option<T>, PortError> {
        if !self.allows(requested_case) {
            return Ok(None);
        }
        decrypt().map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases_are_sorted_by_the_nearest_open_deadline() {
        let day = |text: &str| text.parse::<NaiveDate>().unwrap();
        let case = |id, received, acknowledged: Option<&str>, feedback: Option<&str>| {
            let dates = CaseDates {
                received: day(received),
                acknowledged: acknowledged.map(day),
                feedback: feedback.map(day),
            };
            (Uuid::from_u128(id), dates)
        };
        let done = Some("2027-01-02");
        let sorted = by_deadline(
            vec![
                case(1, "2027-01-01", done, done),
                case(2, "2027-01-01", done, None),
                case(3, "2027-01-20", None, None),
                case(4, "2027-01-10", None, done),
            ],
            day("2027-01-21"),
        );
        let ids: Vec<_> = sorted.iter().map(|(id, ..)| id.as_u128()).collect();
        assert_eq!(ids, [4, 3, 2, 1]);
    }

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
