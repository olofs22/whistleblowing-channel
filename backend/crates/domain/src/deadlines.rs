//! Statutory time limits from the Swedish Whistleblower Act (2021:890).
//!
//! All dates are calendar dates in Swedish time (`Europe/Stockholm`).

use chrono::{Days, Months, NaiveDate};

const ACKNOWLEDGEMENT_PERIOD: Days = Days::new(7);
const FEEDBACK_PERIOD: Months = Months::new(3);
const RETENTION_PERIOD: Months = Months::new(24);

/// Last day to acknowledge receipt of a report (Ch. 5 § 8).
pub fn acknowledgement_due(received: NaiveDate) -> NaiveDate {
    received + ACKNOWLEDGEMENT_PERIOD
}

/// Last day to give the reporter feedback (Ch. 5 § 8).
///
/// The period starts with the acknowledgement, but never later than the day it was due. A late or missing
/// acknowledgement therefore gives no extra time (ADR 0012).
pub fn feedback_due(received: NaiveDate, acknowledged: Option<NaiveDate>) -> NaiveDate {
    let latest_start = acknowledgement_due(received);
    acknowledged.map_or(latest_start, |day| day.min(latest_start)) + FEEDBACK_PERIOD
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeadlineStatus {
    Open,
    Met,
    MetLate,
    Overdue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline {
    /// Last day.
    pub due: NaiveDate,
    pub done_on: Option<NaiveDate>,
    pub status: DeadlineStatus,
}

impl Deadline {
    fn new(due: NaiveDate, done_on: Option<NaiveDate>, today: NaiveDate) -> Self {
        let in_time = done_on.unwrap_or(today) <= due;
        let status = match (done_on, in_time) {
            (None, true) => DeadlineStatus::Open,
            (None, false) => DeadlineStatus::Overdue,
            (Some(_), true) => DeadlineStatus::Met,
            (Some(_), false) => DeadlineStatus::MetLate,
        };
        Self {
            due,
            done_on,
            status,
        }
    }
}

/// What has happened in a case, as far as the deadlines are concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseDates {
    pub received: NaiveDate,
    pub acknowledged: Option<NaiveDate>,
    /// The first time feedback was given.
    pub feedback: Option<NaiveDate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseDeadlines {
    pub acknowledgement: Deadline,
    pub feedback: Deadline,
}

impl CaseDates {
    pub fn deadlines(&self, today: NaiveDate) -> CaseDeadlines {
        CaseDeadlines {
            acknowledgement: Deadline::new(
                acknowledgement_due(self.received),
                self.acknowledged,
                today,
            ),
            feedback: Deadline::new(
                feedback_due(self.received, self.acknowledged),
                self.feedback,
                today,
            ),
        }
    }
}

impl CaseDeadlines {
    /// The nearest deadline that has not been met, also when it has passed.
    pub fn next_due(&self) -> Option<NaiveDate> {
        [self.acknowledgement, self.feedback]
            .into_iter()
            .filter(|deadline| deadline.done_on.is_none())
            .map(|deadline| deadline.due)
            .min()
    }
}

/// Last day personal data in a closed case may be kept (Ch. 7 § 8, Ch. 8 § 4).
pub fn deletion_due(closed: NaiveDate) -> NaiveDate {
    closed + RETENTION_PERIOD
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> NaiveDate {
        text.parse().expect("test date should be valid")
    }

    #[test]
    fn acknowledgement_is_due_seven_days_after_receipt() {
        assert_eq!(acknowledgement_due(date("2026-12-28")), date("2027-01-04"));
    }

    #[test]
    fn feedback_is_due_three_months_after_acknowledgement() {
        let due = feedback_due(date("2027-01-10"), Some(date("2027-01-12")));
        assert_eq!(due, date("2027-04-12"));
    }

    #[test]
    fn feedback_period_starts_after_seven_days_without_acknowledgement() {
        assert_eq!(feedback_due(date("2027-01-10"), None), date("2027-04-17"));
    }

    #[test]
    fn a_late_acknowledgement_gives_no_extra_time_for_feedback() {
        let on_the_last_day = feedback_due(date("2027-01-10"), Some(date("2027-01-17")));
        let late = feedback_due(date("2027-01-10"), Some(date("2027-02-20")));
        assert_eq!(on_the_last_day, date("2027-04-17"));
        assert_eq!(late, date("2027-04-17"));
    }

    #[test]
    fn a_deadline_includes_its_last_day() {
        let due = date("2027-01-17");
        let status = |done: Option<&str>, today| Deadline::new(due, done.map(date), today).status;
        let later = date("2027-03-01");
        assert_eq!(status(None, due), DeadlineStatus::Open);
        assert_eq!(status(None, date("2027-01-18")), DeadlineStatus::Overdue);
        assert_eq!(status(Some("2027-01-17"), later), DeadlineStatus::Met);
        assert_eq!(status(Some("2027-01-18"), later), DeadlineStatus::MetLate);
    }

    #[test]
    fn the_next_deadline_is_the_nearest_one_that_is_not_met() {
        let next = |acknowledged: Option<&str>, feedback: Option<&str>| {
            CaseDates {
                received: date("2027-01-10"),
                acknowledged: acknowledged.map(date),
                feedback: feedback.map(date),
            }
            .deadlines(date("2027-02-01"))
            .next_due()
        };
        assert_eq!(next(None, None), Some(date("2027-01-17")));
        assert_eq!(next(Some("2027-01-12"), None), Some(date("2027-04-12")));
        // Feedback does not replace a missing acknowledgement.
        assert_eq!(next(None, Some("2027-01-20")), Some(date("2027-01-17")));
        assert_eq!(next(Some("2027-01-12"), Some("2027-01-20")), None);
    }

    #[test]
    fn feedback_due_is_clamped_to_the_end_of_a_short_month() {
        let in_leap_year = feedback_due(date("2027-11-29"), Some(date("2027-11-30")));
        assert_eq!(in_leap_year, date("2028-02-29"));

        let in_common_year = feedback_due(date("2026-11-29"), Some(date("2026-11-30")));
        assert_eq!(in_common_year, date("2027-02-28"));
    }

    #[test]
    fn deletion_is_due_two_years_after_closing() {
        assert_eq!(deletion_due(date("2027-05-20")), date("2029-05-20"));
        assert_eq!(deletion_due(date("2028-02-29")), date("2030-02-28"));
    }
}
