use application::ports::Clock;
use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Europe::Stockholm;

#[derive(Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> NaiveDate {
        swedish_date(Utc::now())
    }
}

fn swedish_date(time: DateTime<Utc>) -> NaiveDate {
    time.with_timezone(&Stockholm).date_naive()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_date_changes_at_midnight_in_sweden() {
        for (utc, date) in [
            ("2027-01-10T22:59:59Z", "2027-01-10"),
            ("2027-01-10T23:00:00Z", "2027-01-11"),
            ("2027-07-10T22:00:00Z", "2027-07-11"),
        ] {
            assert_eq!(
                swedish_date(utc.parse().unwrap()),
                date.parse::<NaiveDate>().unwrap()
            );
        }
    }
}
