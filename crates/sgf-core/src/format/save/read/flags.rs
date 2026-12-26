//! Whether what holds a flag is still in the save.

use crate::format::save::read::table_rows::is_live;
use crate::ops::{FlagHolder, OpError};
use crate::session::Session;
use crate::validate::links::Table;

/// Whether the save still holds `holder`.
pub(crate) fn stands(s: &Session, holder: FlagHolder) -> Result<bool, OpError> {
    match holder {
        FlagHolder::Galaxy => Ok(true),
        FlagHolder::System { system } => Ok(s.graph.systems.contains_key(&system)),
        FlagHolder::Body { body } => is_live(&s.doc, Table::Planet, body),
        FlagHolder::Country { country } => is_live(&s.doc, Table::Country, country),
    }
}
