//! What day-one's `distar.8000` rolled for the L-Cluster, read back from the save's global
//! flags: `sgf_core::format::save::galaxy::lgate` names the flags and picks the outcome.

use crate::message::Message;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum LGateOutcome {
    GrayTempest,
    LDrakes,
    DessanuConsonance,
    Empty,
}

impl LGateOutcome {
    /// What the game calls the outcome.
    pub fn message(self) -> Message {
        Message::new(match self {
            Self::GrayTempest => "core.l_gate.gray_tempest",
            Self::LDrakes => "core.l_gate.l_drakes",
            Self::DessanuConsonance => "core.l_gate.dessanu_consonance",
            Self::Empty => "core.l_gate.empty",
        })
    }
}

/// `None` when the galaxy has no L-Gate, or for a document that carries no global flags
/// (a scenario).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LGate {
    pub outcome: LGateOutcome,
    /// A gate has been opened (`l_cluster_opened`).
    pub opened: bool,
}
