//! Why an edit of a megastructure, or an add of a habitat or a ring world, is refused.

use std::fmt;

use crate::message::Message;
use crate::ops::OpError;

/// An edit a megastructure turns away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MegastructureEdit {
    Delete,
    Move,
    SetType,
}

impl MegastructureEdit {
    /// The refusal of this edit on megastructure `id` of type `kind`, for `reason`.
    pub(crate) fn refused(self, id: u32, kind: &str, reason: Message) -> OpError {
        let key = match self {
            Self::Delete => "errors.op.megastructure_kept.delete",
            Self::Move => "errors.op.megastructure_kept.move",
            Self::SetType => "errors.op.megastructure_kept.set_type",
        };
        OpError::refused(
            Message::new(key)
                .arg("megastructure", id.to_string())
                .arg("kind", kind)
                .arg("reason", reason),
        )
    }
}

/// What [`OpError::MegastructureRefused`] turns away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusedStructure {
    Habitat,
    RingWorld,
    /// A megastructure of this type.
    Type(String),
}

impl RefusedStructure {
    /// The refusal of adding it, for its argument `reason`.
    pub(super) fn refusal(&self) -> Message {
        match self {
            Self::Habitat => Message::new("errors.op.megastructure_refused.habitat"),
            Self::RingWorld => Message::new("errors.op.megastructure_refused.ring_world"),
            Self::Type(kind) => {
                Message::new("errors.op.megastructure_refused.type").arg("kind", kind)
            }
        }
    }
}

/// Why an add of a megastructure, a habitat or a ring world is refused. Each reason names
/// what the caller needs to word it for the player; [`Self::message`] gives the core's own text.
#[derive(Debug, Clone, PartialEq)]
pub enum MegastructureRefusal {
    /// The system, named `place`, already has a bypass of type `kind`.
    BypassPresent { place: Message, kind: String },
    /// Planet `body`, named `planet`, has megastructure row `row`, or with none, the flag the
    /// game sets on a body a megastructure was built at.
    HoldsMegastructure {
        body: u32,
        planet: Message,
        row: Option<u32>,
    },
    /// Planet `body`, named `planet`, has the flag `has_orbital` the game sets on a body an
    /// orbital stands at, and the game keeps one orbital to a body.
    HoldsOrbital { body: u32, planet: Message },
    /// Planet `body`, named `planet`, orbits planet `parent`, named `orbits`, and no habitat
    /// or other spawned planet goes round a body that does.
    RoundSatellite {
        body: u32,
        planet: Message,
        parent: u32,
        orbits: Message,
    },
    /// The system, named `place`, has no star for a ring world to stand round.
    NoStar { place: Message },
    /// The system, named `place`, has `count` stars, and a ring world stands round one.
    ManyStars { place: Message, count: usize },
    /// `part` of the system named `place` is part of a ring world at `orbit`, within the slack
    /// of a radius the new ring stands at.
    RingOverlap {
        place: Message,
        part: RingPart,
        orbit: f64,
    },
    /// Any other reason, as the core words it.
    Other(Message),
}

/// What part of a ring world stands in a new ring's way.
#[derive(Debug, Clone, PartialEq)]
pub enum RingPart {
    /// Planet `planet`, named `name`.
    Segment {
        planet: u32,
        name: Message,
    },
    Row {
        megastructure: u32,
        kind: String,
    },
}

impl MegastructureRefusal {
    /// The reason as the player reads it.
    pub fn message(&self) -> Message {
        match self {
            Self::BypassPresent { place, kind } => Message::new("errors.refusal.bypass_present")
                .arg("place", place.clone())
                .arg("kind", kind),
            Self::HoldsMegastructure {
                planet,
                row: Some(row),
                ..
            } => Message::new("errors.refusal.holds_megastructure")
                .arg("planet", planet.clone())
                .arg("row", row.to_string()),
            Self::HoldsMegastructure {
                planet, row: None, ..
            } => Message::new("errors.refusal.megastructure_built").arg("planet", planet.clone()),
            Self::HoldsOrbital { planet, .. } => {
                Message::new("errors.refusal.holds_orbital").arg("planet", planet.clone())
            }
            Self::RoundSatellite { planet, orbits, .. } => {
                Message::new("errors.refusal.round_satellite")
                    .arg("planet", planet.clone())
                    .arg("orbits", orbits.clone())
            }
            Self::NoStar { place } => {
                Message::new("errors.refusal.no_star").arg("place", place.clone())
            }
            Self::ManyStars { place, count } => Message::new("errors.refusal.many_stars")
                .arg("place", place.clone())
                .count(*count),
            Self::RingOverlap {
                place,
                part: RingPart::Segment { name, .. },
                orbit,
            } => Message::new("errors.refusal.ring_segment")
                .arg("name", name.clone())
                .arg("place", place.clone())
                .arg("orbit", crate::number(*orbit)),
            Self::RingOverlap {
                place,
                part:
                    RingPart::Row {
                        megastructure,
                        kind,
                    },
                orbit,
            } => Message::new("errors.refusal.ring_row")
                .arg("megastructure", megastructure.to_string())
                .arg("kind", kind)
                .arg("place", place.clone())
                .arg("orbit", crate::number(*orbit)),
            Self::Other(reason) => reason.clone(),
        }
    }
}

impl fmt::Display for MegastructureRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message().fmt(f)
    }
}
