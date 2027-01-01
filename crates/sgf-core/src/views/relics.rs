//! Which empires have which relics.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The relics of one empire, each by the save's own key, in the order it got them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpireRelics {
    pub country: u32,
    pub relics: Vec<String>,
}
