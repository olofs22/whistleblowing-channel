//! Rules shared by every text that a person writes.

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the text is too long")]
pub struct TooLong;

/// Trims the text. A blank text counts as not given. The limit counts characters, not bytes, so that it is the same
/// in every language.
pub(crate) fn normalize(value: &str, max: usize) -> Result<Option<String>, TooLong> {
    let value = value.trim();
    if value.chars().count() > max {
        return Err(TooLong);
    }
    Ok((!value.is_empty()).then(|| value.to_owned()))
}
