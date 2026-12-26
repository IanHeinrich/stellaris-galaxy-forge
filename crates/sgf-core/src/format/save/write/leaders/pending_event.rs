//! Events left waiting on a country, which the game fires itself once their days have passed.

use crate::Span;
use crate::cst::Node;
use crate::emit::scope::country_scope;
use crate::emit::{Lines, inline, quoted};
use crate::format::save::pending_events::{module, waiting};
use crate::format::save::write::leaders::leader_edits::check_fits;
use crate::format::save::write::place::{self, insert_key};
use crate::keys;
use crate::ops::rules::{Form, check_text, refused_of};
use crate::ops::{Edit, OpError};
use crate::session::Session;
use crate::views::leader_roster::PendingEvent;

/// Write each of `events` that is not waiting already in the country `country` that `edit` holds,
/// after the last it has waiting, or ahead of all else in its event module.
pub(crate) fn add(
    edit: &mut Edit,
    s: &Session,
    country: u32,
    events: &[PendingEvent],
) -> Result<(), OpError> {
    if events.is_empty() {
        return Ok(());
    }
    let (entity, src) = (edit.entity()?, &edit.buf);
    let module = module(entity, src)
        .ok_or_else(|| refused_of(&s.graph, "errors.op.no_event_module", country))?;
    let waits = |new: &&PendingEvent| waiting(entity, src, &new.event).next().is_some();
    let new: Vec<&PendingEvent> = events.iter().filter(|new| !waits(new)).collect();
    if new.is_empty() {
        return Ok(());
    }
    let last = module.find_all(keys::DELAYED_EVENT, src).last();
    let (last, first) = (
        last.map(|event| event.span()),
        module.children().first().map(|other| other.span()),
    );
    let text = |indent: &[u8]| blocks(indent, country, &new);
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

/// Take `event` out of those waiting in the country `edit` holds. Whether any was.
pub(crate) fn take_out(edit: &mut Edit, event: &str) -> Result<bool, OpError> {
    let spans: Vec<Span> = waiting(edit.entity()?, &edit.buf, event)
        .map(Node::span)
        .collect();
    for &span in &spans {
        edit.bytes().remove_statement(span);
    }
    Ok(!spans.is_empty())
}

/// Refuse an event a save cannot hold.
pub(crate) fn check(event: &PendingEvent) -> Result<(), OpError> {
    check_text("errors.what.event", &event.event, Form::Bare)?;
    check_fits("errors.what.event_days", i64::from(event.days))
}

/// `events` as statements written where one indented `indent` stands, each in the shape the game
/// writes one that `country` fired at itself. The game drops one without a `scope` unfired.
fn blocks(indent: &[u8], country: u32, events: &[&PendingEvent]) -> String {
    let mut w = Lines::new(indent);
    for PendingEvent { event, days } in events {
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
