//! Why a text can't be indexed.

use crate::message::Message;

/// The reason of the error raised past the most statements a scan may record.
pub(super) const TOO_MANY: &str = "too many statements";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub struct ScanError {
    pub offset: usize,
    pub reason: &'static str,
}

impl ScanError {
    /// Text that could not be read, as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        if self.reason == TOO_MANY {
            return Message::new("errors.too_many_statements");
        }
        Message::new("errors.at_byte")
            .arg("reason", self.reason)
            .arg("offset", self.offset.to_string())
    }
}

impl std::fmt::Display for ScanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}
