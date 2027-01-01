//! Messages between the reporter and the case handlers.

use std::fmt;

use thiserror::Error;

use crate::text::{TooLong, normalize};

pub const MAX_MESSAGE: usize = 5_000;
/// Most messages that a reporter can send in one case. Case handlers have no limit, so that they can always answer.
pub const MAX_REPORTER_MESSAGES: i64 = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Author {
    Reporter,
    CaseHandler,
}

/// A case handler decides the kind, because software cannot judge what a text says (ADR 0012).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    /// The only kind that a reporter can send.
    Message,
    /// Confirms that the report has been received. A case has at most one.
    Acknowledgement,
    /// Says what has been done and why. The first one in a case meets the deadline.
    Feedback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum InvalidMessage {
    #[error("the message is empty")]
    Empty,
    #[error("the message is too long")]
    TooLong,
}

/// The text of a valid message. Confidential.
#[derive(Clone, PartialEq, Eq)]
pub struct MessageText(String);

impl MessageText {
    pub fn new(text: &str) -> Result<Self, InvalidMessage> {
        normalize(text, MAX_MESSAGE)
            .map_err(|TooLong| InvalidMessage::TooLong)?
            .map(Self)
            .ok_or(InvalidMessage::Empty)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Never prints the content.
impl fmt::Debug for MessageText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MessageText(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_and_too_long_messages() {
        assert_eq!(MessageText::new(" \n"), Err(InvalidMessage::Empty));
        assert!(MessageText::new(&"å".repeat(MAX_MESSAGE)).is_ok());
        assert_eq!(
            MessageText::new(&"å".repeat(MAX_MESSAGE + 1)),
            Err(InvalidMessage::TooLong)
        );
    }

    #[test]
    fn debug_output_hides_the_content() {
        let message = MessageText::new("secret").unwrap();
        assert!(!format!("{message:?}").contains("secret"));
    }
}
