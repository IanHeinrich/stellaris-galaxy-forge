//! Why a text or a number an edit writes is refused.

use crate::message::Message;

/// What keeps [`crate::ops::OpError::InvalidText`] out of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFault {
    /// A character that would need an escape between quotes.
    Quoted,
    /// A character that can't stand in a key the game looks up.
    Bare,
    /// A number above the most a signed 32-bit one holds.
    Number,
}

impl TextFault {
    /// The refusal of `text` as what the message `what` names.
    pub(super) fn message(self, what: &'static str, text: &str) -> Message {
        match self {
            Self::Quoted => {
                Message::new("errors.op.invalid_text.quoted").arg("text", format!("{text:?}"))
            }
            Self::Bare => {
                Message::new("errors.op.invalid_text.bare").arg("text", format!("{text:?}"))
            }
            Self::Number => Message::new("errors.op.invalid_text.number")
                .arg("text", text)
                .arg("most", i32::MAX.to_string()),
        }
        .arg("what", Message::new(what))
    }
}
