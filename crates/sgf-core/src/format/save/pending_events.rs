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
/// when nothing is waiting. Some space creatures and hidden countries have none.
pub(crate) fn module<'n>(entity: &'n Node, src: &[u8]) -> Option<&'n Node> {
    entity
        .find(keys::MODULES, src)?
        .find(keys::STANDARD_EVENT_MODULE, src)
        .filter(|module| module.scalar_span().is_none())
}

/// Each time `event` waits in the country `entity`.
pub(crate) fn waiting<'n>(
    entity: &'n Node,
    src: &'n [u8],
    event: &'n str,
) -> impl Iterator<Item = &'n Node> {
    module(entity, src)
        .into_iter()
        .flat_map(move |module| module.find_all(keys::DELAYED_EVENT, src))
        .filter(move |pending| read::scalar(pending, keys::EVENT, src) == Some(event))
}

/// The first country event `event` is waiting to fire for.
pub(crate) fn awaited_by(doc: &Document, event: &str) -> Result<Option<u32>, ProjectionError> {
    let countries = rows_containing(doc, EntityKind::Country.into(), event.as_bytes())?;
    Ok(countries
        .into_iter()
        .find(|row| waiting(&row.node, row.src, event).next().is_some())
        .map(|row| row.id))
}
