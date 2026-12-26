//! What a command failure crosses IPC as.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::archive;
use crate::document;
use crate::message::{Message, MessageArg};
use crate::ops::OpError;
use crate::ops::switches::KnownProblem;

/// Every command failure crosses IPC as this.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SgfError {
    pub kind: ErrorKind,
    pub message: Message,
    /// The known problem that turned the edit off, when that is why it was refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<Box<KnownProblem>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// No save is open.
    NoSession,
    /// The file or entity does not exist.
    NotFound,
    /// Reading or writing the file failed.
    Io,
    /// The save's text could not be parsed or projected.
    Format,
    /// An op was refused (precondition failed).
    Op,
    /// No Stellaris install was found; the message lists the searched paths.
    NoInstall,
    /// Something else wrote the file after it was opened or last saved; saving again with
    /// `force` writes over it, keeping that version as the backup.
    ChangedOnDisk,
}

impl SgfError {
    pub fn new(kind: ErrorKind, message: Message) -> Self {
        Self {
            kind,
            message,
            problem: None,
        }
    }

    /// A failure whose text came from outside the editor, such as the operating system's,
    /// which the app shows as it was written.
    pub fn detail(kind: ErrorKind, detail: impl Into<String>) -> Self {
        Self::new(kind, Message::text(detail))
    }

    pub fn no_session() -> Self {
        Self::new(ErrorKind::NoSession, Message::new("errors.no_session"))
    }

    pub fn not_found(what: impl Into<MessageArg>) -> Self {
        Self::new(
            ErrorKind::NotFound,
            Message::new("errors.not_found").arg("what", what),
        )
    }

    /// No game data is loaded, and `action` needs it: what the player was doing, worded to
    /// follow "load game data to".
    pub fn no_game_data(action: Message) -> Self {
        Self::new(
            ErrorKind::Op,
            Message::new("errors.no_game_data").arg("action", action),
        )
    }
}

impl std::fmt::Display for SgfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message.fmt(f)
    }
}

impl From<archive::Error> for SgfError {
    fn from(e: archive::Error) -> Self {
        let kind = match &e {
            archive::Error::Meta(_) | archive::Error::MetaField(_) => ErrorKind::Format,
            archive::Error::Io { source, .. } => io_kind(source),
            _ => ErrorKind::Io,
        };
        Self::new(kind, e.message())
    }
}

impl From<document::Error> for SgfError {
    fn from(e: document::Error) -> Self {
        match e {
            document::Error::Archive(e) => e.into(),
            document::Error::Scan(_) | document::Error::Scenario(_) => {
                Self::new(ErrorKind::Format, e.message())
            }
            document::Error::Io { ref source, .. } => Self::new(io_kind(source), e.message()),
            document::Error::NoPath
            | document::Error::LinksBroken { .. }
            | document::Error::LinksDisagree { .. }
            | document::Error::CopyOverOriginal { .. }
            | document::Error::BackupName { .. }
            | document::Error::NotABackup { .. }
            | document::Error::NoBackup { .. }
            | document::Error::BackupNameTaken { .. }
            | document::Error::BackupUnreadable { .. } => Self::new(ErrorKind::Io, e.message()),
            document::Error::UnsavedEdits => Self::new(ErrorKind::Op, e.message()),
            document::Error::ChangedOnDisk { .. } => {
                Self::new(ErrorKind::ChangedOnDisk, e.message())
            }
        }
    }
}

/// A file the operating system says is not there crosses as [`ErrorKind::NotFound`], so
/// the app need not read the wording it said it in.
fn io_kind(e: &std::io::Error) -> ErrorKind {
    match e.kind() {
        std::io::ErrorKind::NotFound => ErrorKind::NotFound,
        _ => ErrorKind::Io,
    }
}

impl From<OpError> for SgfError {
    fn from(e: OpError) -> Self {
        let failure = Self::new(e.kind(), e.message());
        match e {
            OpError::TurnedOff(problem) => Self {
                problem: Some(problem),
                ..failure
            },
            _ => failure,
        }
    }
}
