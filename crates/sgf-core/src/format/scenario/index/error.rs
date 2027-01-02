use crate::cst::CstError;
use crate::message::Message;
use crate::overlay::OverlayError;
use crate::scan;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    Dynamic,
    NotAScenario,
    NotOneStatement { count: usize },
    NotABlock,
    SystemId { offset: usize, text: String },
    MissingId { offset: usize },
    InvalidName(String),
    Scan(#[from] scan::ScanError),
    Cst(#[from] CstError),
    Overlay(#[from] OverlayError),
}

impl Error {
    /// Why the file is not a scenario the editor opens, as the player reads it; `Display` is
    /// its English.
    pub fn message(&self) -> Message {
        match self {
            Self::Dynamic => Message::new("errors.scenario.dynamic"),
            Self::NotAScenario => Message::new("errors.scenario.not_a_scenario"),
            Self::NotOneStatement { count } => {
                Message::new("errors.scenario.not_one_statement").count(*count)
            }
            Self::NotABlock => Message::new("errors.scenario.not_a_block"),
            Self::SystemId { offset, text } => Message::new("errors.scenario.system_id")
                .arg("text", text)
                .arg("offset", offset.to_string()),
            Self::MissingId { offset } => {
                Message::new("errors.scenario.missing_id").arg("offset", offset.to_string())
            }
            Self::InvalidName(name) => {
                Message::new("errors.scenario.invalid_name").arg("name", format!("{name:?}"))
            }
            Self::Scan(e) => e.message(),
            Self::Cst(e) => e.message(),
            Self::Overlay(e) => e.message(),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}
