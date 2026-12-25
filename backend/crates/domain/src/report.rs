//! What a reporter submits.

use std::fmt;

use thiserror::Error;

/// Counted in characters, not bytes, so that the limit is the same in every language.
pub const MAX_WHAT_HAPPENED: usize = 20_000;
pub const MAX_WHERE_AND_WHEN: usize = 2_000;
pub const MAX_REPORTER_IDENTITY: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum InvalidReport {
    #[error("the report does not say what happened")]
    Empty,
    #[error("a text in the report is too long")]
    TooLong,
}

/// A valid report. Everything in it is confidential.
#[derive(Clone, PartialEq, Eq)]
pub struct Report {
    what_happened: String,
    where_and_when: Option<String>,
    reporter_identity: Option<String>,
}

impl Report {
    /// Trims every text. Optional texts that are blank count as not given.
    pub fn new(
        what_happened: &str,
        where_and_when: Option<&str>,
        reporter_identity: Option<&str>,
    ) -> Result<Self, InvalidReport> {
        Ok(Self {
            what_happened: text(what_happened, MAX_WHAT_HAPPENED)?.ok_or(InvalidReport::Empty)?,
            where_and_when: text(where_and_when.unwrap_or_default(), MAX_WHERE_AND_WHEN)?,
            reporter_identity: text(reporter_identity.unwrap_or_default(), MAX_REPORTER_IDENTITY)?,
        })
    }

    pub fn what_happened(&self) -> &str {
        &self.what_happened
    }

    pub fn where_and_when(&self) -> Option<&str> {
        self.where_and_when.as_deref()
    }

    /// Name or contact details, only if the reporter chose to give them.
    pub fn reporter_identity(&self) -> Option<&str> {
        self.reporter_identity.as_deref()
    }
}

/// Never prints the content.
impl fmt::Debug for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Report").finish_non_exhaustive()
    }
}

fn text(value: &str, max: usize) -> Result<Option<String>, InvalidReport> {
    let value = value.trim();
    if value.chars().count() > max {
        return Err(InvalidReport::TooLong);
    }
    Ok((!value.is_empty()).then(|| value.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_a_description() {
        assert_eq!(Report::new(" \n ", None, None), Err(InvalidReport::Empty));
    }

    #[test]
    fn treats_blank_optional_texts_as_not_given() {
        let report = Report::new(" It happened ", Some("  "), Some("")).unwrap();
        assert_eq!(report.what_happened(), "It happened");
        assert_eq!(report.where_and_when(), None);
        assert_eq!(report.reporter_identity(), None);
    }

    #[test]
    fn counts_characters_and_not_bytes() {
        let longest = "å".repeat(MAX_WHAT_HAPPENED);
        assert!(Report::new(&longest, None, None).is_ok());
        assert_eq!(
            Report::new(&format!("{longest}å"), None, None),
            Err(InvalidReport::TooLong)
        );
    }

    #[test]
    fn limits_the_optional_texts() {
        let place = "a".repeat(MAX_WHERE_AND_WHEN + 1);
        let name = "a".repeat(MAX_REPORTER_IDENTITY + 1);
        assert_eq!(
            Report::new("x", Some(&place), None),
            Err(InvalidReport::TooLong)
        );
        assert_eq!(
            Report::new("x", None, Some(&name)),
            Err(InvalidReport::TooLong)
        );
    }

    #[test]
    fn debug_output_hides_the_content() {
        let report = Report::new("secret", Some("secret"), Some("secret")).unwrap();
        assert!(!format!("{report:?}").contains("secret"));
    }
}
