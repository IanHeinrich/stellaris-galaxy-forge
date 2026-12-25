//! `AddGray`: the event that has the game make Gray for an empire.

use crate::entity::facts::gray::{GRAY, GrayPresence, presence};
use crate::format::save::write::pending_event;
use crate::format::save::write::restore::Saved;
use crate::format::save::write::shared::live_country;
use crate::message::Message;
use crate::ops::rules::named_country;
use crate::ops::{OpError, Plan, Planned, SavedTable};
use crate::session::Session;
use crate::views::leader_roster::PendingEvent;

/// The fewest days a pending event is seen to wait: one fires on the first day played.
const DAYS: u32 = 1;

/// Once the event fires, the game makes Gray's country and leader and has the empire meet them, and
/// the player picks a form. The event goes after the last `delayed_event` of the country's
/// `standard_event_module`, or first in a module without any, in the shape the game writes one.
pub(crate) fn plan_add(plan: &mut Plan, s: &Session, country: u32) -> Result<Planned, OpError> {
    let mut saved = Saved::default();
    saved.keep_held(&s.doc, SavedTable::Country, country)?;
    let edit = live_country(plan, &s.doc, country)?;
    check_absent(s)?;
    let event = PendingEvent {
        event: GRAY.event.to_owned(),
        days: DAYS,
    };
    pending_event::add(edit, country, &[event])?;
    let description =
        Message::new("ops.added_gray").arg("empire", named_country(&s.graph, country));
    Ok(Planned {
        inverse: saved.undoing(&description),
        description,
    })
}

/// Refuse a second Gray. The game would make one, but it keeps track of the last alone, and the
/// first could never change form again.
fn check_absent(s: &Session) -> Result<(), OpError> {
    let named = |country| named_country(&s.graph, country);
    let refusal = match presence(&s.doc, &s.graph)? {
        GrayPresence::Absent => return Ok(()),
        GrayPresence::Joined { country: Some(id) } => {
            Message::new("errors.unchanged.gray_joined").arg("empire", named(id))
        }
        GrayPresence::Joined { country: None } => Message::new("errors.unchanged.gray_present"),
        GrayPresence::OnTheWay { country } => {
            Message::new("errors.unchanged.gray_on_the_way").arg("empire", named(country))
        }
    };
    Err(OpError::unchanged(refusal))
}
