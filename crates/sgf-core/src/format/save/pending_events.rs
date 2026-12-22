//! The events waiting to fire for a country: the `delayed_event` blocks of its
//! `standard_event_module`.

use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::rows_containing;
use crate::keys;
use crate::projections::galaxy::ProjectionError;
use crate::projections::read;

/// The module of the country `entity` that holds its pending events. Every empire has one, empty
/// when nothing is waiting; space creatures and hidden countries have none.
pub(crate) fn module<'n>(entity: &'n Node, src: &[u8]) -> Option<&'n Node> {
    entity
        .find(keys::MODULES, src)?
        .find(keys::STANDARD_EVENT_MODULE, src)
        .filter(|module| module.scalar_span().is_none())
}

/// The first country event `event` is waiting to fire for.
pub(crate) fn awaited_by(doc: &Document, event: &str) -> Result<Option<u32>, ProjectionError> {
    let countries = rows_containing(doc, EntityKind::Country.into(), event.as_bytes())?;
    let waits = |entity: &Node, src: &[u8]| {
        module(entity, src).is_some_and(|module| {
            module
                .find_all(keys::DELAYED_EVENT, src)
                .any(|pending| read::scalar(pending, keys::EVENT, src) == Some(event))
        })
    };
    Ok(countries
        .into_iter()
        .find(|row| waits(&row.node, row.src))
        .map(|row| row.id))
}
