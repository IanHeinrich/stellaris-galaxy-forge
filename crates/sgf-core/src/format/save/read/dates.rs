//! The dates a save gives: its day one and its current date.

use crate::archive;
use crate::date::GameDate;
use crate::document::Document;
use crate::format::save::entity_at;
use crate::keys::{self, GAME_STARTED};
use crate::ops::{OpError, ParseAt};
use crate::overlay::Anchor;

/// The save's day one: the date of its global `game_started` flag, which a mod that moves the
/// start year moves too, or [`GameDate::START`] once that flag is gone.
pub(crate) fn day_one(doc: &Document) -> String {
    doc.index()
        .section(keys::FLAGS)
        .and_then(|section| {
            entity_at(doc, Anchor::Original(section.stmt))
                .ok()
                .flatten()
        })
        .and_then(|(flags, bytes)| {
            let date = flags.find(GAME_STARTED, bytes)?.scalar_str(bytes)?;
            Some(date.to_owned())
        })
        .unwrap_or_else(|| GameDate::START.hours().to_string())
}

/// The save's current date, as its `meta` repeats it.
pub(crate) fn today(doc: &Document) -> Result<GameDate, OpError> {
    let date = archive::parse_meta(doc.meta())
        .map(|meta| meta.date)
        .map_err(|_| OpError::MissingKey(keys::meta::DATE))?;
    date.parse()
        .map_err(|_| OpError::parse(ParseAt::Meta, 0, format!("date {date:?} is not a date")))
}
