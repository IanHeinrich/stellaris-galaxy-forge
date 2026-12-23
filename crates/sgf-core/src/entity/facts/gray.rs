//! Whether a save has Gray, the leader who turns into a ship or an army.

use crate::document::Document;
use crate::format::save::{event_targets, pending_events};
use crate::ops::EventTargetOf;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError};

/// What the base game's scripts call Gray and what goes with them.
pub struct GrayScript {
    /// The key of their name.
    pub name: &'static str,
    /// The event that makes them for the country it fires for.
    pub event: &'static str,
    /// The type of the country the event makes for them, which stays while they change form.
    pub country_type: &'static str,
    /// The global event target the event points at the empire they join.
    pub owner_target: &'static str,
}

pub const GRAY: GrayScript = GrayScript {
    name: "NAME_Gray",
    event: "graygoo.499",
    country_type: "gray",
    owner_target: "gray_owner",
};

/// Where a save has Gray.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrayPresence {
    /// The game has made them, for empire `country` when the save says whom.
    Joined {
        country: Option<u32>,
    },
    /// The event that makes them is waiting to fire for `country`.
    OnTheWay {
        country: u32,
    },
    Absent,
}

pub(crate) fn presence(
    doc: &Document,
    graph: &GalaxyGraph,
) -> Result<GrayPresence, ProjectionError> {
    let target = event_targets::find(doc, GRAY.owner_target).map(|(_, target)| target.target);
    let made = (graph.countries.iter()).any(|country| country.country_type == GRAY.country_type);
    if made || target.is_some() {
        let country = match target {
            Some(Some(EventTargetOf::Country { country })) => Some(country),
            _ => None,
        };
        return Ok(GrayPresence::Joined { country });
    }
    Ok(match pending_events::awaited_by(doc, GRAY.event)? {
        Some(country) => GrayPresence::OnTheWay { country },
        None => GrayPresence::Absent,
    })
}
