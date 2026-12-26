//! Where a country's capital stands, and whether a pre-FTL country is on its way to its next age.

use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, rows_where};
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::table_rows::{Found, IdLines, live, some_id, some_ids};
use crate::keys;
use crate::ops::{OpError, SavedTable, TECH_PROGRESS_SITUATION};
use crate::projections::read;

/// The planet the capital of country `country` stands on, `None` when it has none.
pub(crate) fn capital_planet(doc: &Document, country: u32) -> Result<Option<u32>, OpError> {
    let found = live(doc, SavedTable::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    let capital = some_id(&found.node, keys::CAPITAL, found.src);
    let planets = colony_planets(doc, capital.as_slice())?;
    Ok(planets.first().map(|&(_, planet)| planet))
}

/// Each of `colonies` a planet holds, with that planet.
pub(crate) fn colony_planets(doc: &Document, colonies: &[u32]) -> Result<Vec<(u32, u32)>, OpError> {
    if colonies.is_empty() {
        return Ok(Vec::new());
    }
    let lines = IdLines::new(keys::COLONY, colonies);
    let planets = rows_where(doc, Table::Entity(EntityKind::Planet), |bytes| {
        lines.found_in(bytes)
    })?;
    Ok(planets
        .iter()
        .filter_map(|planet| {
            let colony = colony_of(doc, &planet.node, planet.src)?;
            colonies.contains(&colony).then_some((colony, planet.id))
        })
        .collect())
}

/// Whether country `country` has the situation that moves it to its next age.
pub(crate) fn progresses(doc: &Document, country: u32) -> Result<bool, OpError> {
    let found = live(doc, SavedTable::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    Ok(!progress(doc, &found.node, found.src)?.is_empty())
}

/// The situations of the country `node` that move it to its next age.
pub(crate) fn progress<'d>(
    doc: &'d Document,
    node: &Node,
    src: &[u8],
) -> Result<Vec<(u32, Found<'d>)>, OpError> {
    let running = node
        .find(keys::EVENTS, src)
        .map_or_else(Vec::new, |events| some_ids(events, keys::SITUATIONS, src));
    let mut progress = Vec::new();
    for id in running {
        if let Some(found) = live(doc, SavedTable::Situation, id)?
            && read::scalar(&found.node, keys::TYPE, found.src) == Some(TECH_PROGRESS_SITUATION)
        {
            progress.push((id, found));
        }
    }
    Ok(progress)
}
