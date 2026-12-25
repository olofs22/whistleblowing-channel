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
/// Without an acknowledgement, the period starts when the acknowledgement was due.
pub fn feedback_due(received: NaiveDate, acknowledged: Option<NaiveDate>) -> NaiveDate {
    let start = acknowledged.unwrap_or_else(|| acknowledgement_due(received));
    start + FEEDBACK_PERIOD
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
