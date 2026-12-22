//! Events left waiting on a country, which the game fires itself once their days have passed.

use crate::emit::scope::country_scope;
use crate::emit::{Lines, inline, quoted};
use crate::format::save::pending_events::module;
use crate::format::save::write::place::{self, insert_key};
use crate::keys;
use crate::ops::{Edit, OpError};

/// Event `event`, to fire `days` days on.
pub(crate) struct PendingEvent<'a> {
    pub event: &'a str,
    pub days: u32,
}

/// Write `events` in the country `country` that `edit` holds, after the last it has waiting, or
/// ahead of all else in its event module.
pub(crate) fn add(edit: &mut Edit, country: u32, events: &[PendingEvent]) -> Result<(), OpError> {
    if events.is_empty() {
        return Ok(());
    }
    let src = &edit.buf;
    let module = module(edit.entity()?, src).ok_or(OpError::NoEventModule(country))?;
    let waiting = module.find_all(keys::DELAYED_EVENT, src).last();
    let (last, first) = (
        waiting.map(|event| event.span()),
        module.children().first().map(|other| other.span()),
    );
    let text = |indent: &[u8]| blocks(indent, country, events);
    if let Some(last) = last {
        let text = text(&edit.indent(last.start));
        edit.bytes().insert_after(last.end, &text);
        return Ok(());
    }
    if let Some(first) = first {
        let text = text(&edit.indent(first.start));
        edit.bytes().insert_before(first, &text);
        return Ok(());
    }
    let path = [keys::MODULES, keys::STANDARD_EVENT_MODULE];
    insert_key(edit, &path, &place::country::DELAYED_EVENT, text)
}

/// `events` as statements written where one indented `indent` stands, each in the shape the game
/// writes one that `country` fired at itself. The game drops one without a `scope` unfired.
fn blocks(indent: &[u8], country: u32, events: &[PendingEvent]) -> String {
    let mut w = Lines::new(indent);
    for &PendingEvent { event, days } in events {
        w.open(0, keys::DELAYED_EVENT);
        w.pair(1, keys::EVENT, &quoted(event));
        w.pair(1, keys::DAYS, &days.to_string());
        w.open(1, keys::SCOPE);
        country_scope(&mut w, 2, country, event);
        w.open(2, keys::FROM);
        country_scope(&mut w, 3, country, &format!("{event} from"));
        w.close(2);
        w.close(1);
        w.close(0);
    }
    inline(indent, &w.into_bytes())
}
