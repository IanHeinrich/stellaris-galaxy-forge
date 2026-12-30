//! A save planet's entity as an op or a query opens it: the system it stands in, whether it is
//! a star, its anomaly, and what a description calls it.

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::planet::{self, BodyRole};
use crate::format::save::read::bodies::Stored;
use crate::format::save::read_spec::bodies;
use crate::format::save::{HABITAT, planet_entity, planet_system, ring_world};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{BodyWord, named_as, named_body};
use crate::ops::{OpError, StarEdit};
use crate::projections::galaxy::StarClasses;
use crate::projections::read;
use crate::session::Session;

/// The class of a habitat.
const PC_HABITAT: &str = "pc_habitat";

/// A planet's entity as it stands now, and the system it stands in.
pub(crate) struct PlanetEntry<'s> {
    pub node: Node,
    pub src: &'s [u8],
    pub system: u32,
}

impl<'s> PlanetEntry<'s> {
    /// Planet `id`'s entity, refused when the save has no such planet or it names no system.
    pub fn open(s: &'s Session, id: u32) -> Result<Self, OpError> {
        let (node, src) = planet_entity(&s.doc, id)?;
        let system = planet_system(&node, src, id)?;
        Ok(Self { node, src, system })
    }

    /// Planet `id`'s entity as [`Self::open`] reads it, refused with `edit` when the body is
    /// a star.
    pub fn open_unless_star(s: &'s Session, id: u32, edit: StarEdit) -> Result<Self, OpError> {
        let entry = Self::open(s, id)?;
        let primary = bodies(&s.doc, entry.system)?.first() == Some(&id);
        if is_star(role(
            &s.doc,
            &entry.node,
            entry.src,
            primary,
            s.star_classes(),
        )) {
            return Err(star_refused(s, &entry.node, entry.src, id, edit));
        }
        Ok(entry)
    }
}

/// What a description calls body `id`: [`named_body`], or [`named_as`] a star for a star, whose
/// name is often its system's.
pub(crate) fn named_planet(s: &Session, id: u32) -> Result<Message, OpError> {
    let PlanetEntry { node, src, system } = PlanetEntry::open(s, id)?;
    let primary = bodies(&s.doc, system)?.first() == Some(&id);
    Ok(
        match is_star(role(&s.doc, &node, src, primary, s.star_classes())) {
            true => named_as(&s.graph.names, BodyWord::Star, &read::name(&node, src), id),
            false => named_entity(s, &node, src, id),
        },
    )
}

/// What a refusal calls body `id`: [`named_planet`], or the id alone when the save cannot say
/// what it is.
pub(crate) fn label_planet(s: &Session, id: u32) -> Message {
    named_planet(s, id)
        .unwrap_or_else(|_| Message::new("core.entity_hash.planet").arg("id", id.to_string()))
}

/// The refusal to delete body `id`, for `reason`.
pub(crate) fn planet_kept(s: &Session, id: u32, reason: Message) -> OpError {
    OpError::PlanetKept {
        body: id,
        name: label_planet(s, id),
        reason,
    }
}

/// The refusal to remove the colony on body `id`, for `reason`.
pub(crate) fn colony_kept(s: &Session, id: u32, reason: Message) -> OpError {
    OpError::ColonyKept {
        body: id,
        name: label_planet(s, id),
        reason,
    }
}

/// The refusal `key` says about body `id`, named by [`label_planet`].
pub(crate) fn refused_on(s: &Session, key: &'static str, id: u32) -> OpError {
    OpError::refused(Message::new(key).arg("body", label_planet(s, id)))
}

/// What a description calls the body whose entity is `node`: [`named_body`] over its name.
pub(crate) fn named_entity(s: &Session, node: &Node, src: &[u8], id: u32) -> Message {
    named_body(&s.graph.names, &read::name(node, src), id)
}

/// The refusal of `edit` on star `id`, whose entity is `node`.
pub(crate) fn star_refused(
    s: &Session,
    node: &Node,
    src: &[u8],
    id: u32,
    edit: StarEdit,
) -> OpError {
    OpError::StarRefused {
        body: id,
        name: named_entity(s, node, src, id),
        edit,
    }
}

/// [`named_as`] for body `id`, a `kind` by where it stands ("moon Lachium Ia #2448"). A planet is
/// called a habitat or an asteroid where it is one.
pub(crate) fn named_planet_as(s: &Session, kind: BodyWord, id: u32) -> Result<Message, OpError> {
    let (node, src) = planet_entity(&s.doc, id)?;
    let kind = match kind {
        BodyWord::Planet if is_habitat(&node, src) => BodyWord::Habitat,
        BodyWord::Planet => planet_word(s, &read::text(&node, keys::PLANET_CLASS, src)),
        kind => kind,
    };
    Ok(named_as(&s.graph.names, kind, &read::name(&node, src), id))
}

/// The word for a body of planet class `class` that is no star or moon. An asteroid is told by its
/// class, since it stays one under a name the player gave it.
pub(crate) fn planet_word(s: &Session, class: &str) -> BodyWord {
    if is_habitat_class(class) {
        BodyWord::Habitat
    } else if s.star_classes().is_asteroid(class) {
        BodyWord::Asteroid
    } else {
        BodyWord::Planet
    }
}

/// What the body whose entity is `node` is in its system, `primary` saying whether the
/// system lists it first.
pub(crate) fn role(
    doc: &Document,
    node: &Node,
    src: &[u8],
    primary: bool,
    stars: &StarClasses,
) -> BodyRole {
    planet::read(doc, node, src).role(primary, stars)
}

/// Whether `role` is a star's: the system's primary or another star.
pub(crate) fn is_star(role: BodyRole) -> bool {
    matches!(role, BodyRole::Primary | BodyRole::Star)
}

/// Whether body `id` of the system whose bodies are `stored` is a star: the system's primary,
/// the first of `stored`, or another star.
pub(crate) fn body_is_star(s: &Session, stored: &[Stored], id: u32) -> Result<bool, OpError> {
    let primary = stored.first().is_some_and(|b| b.body.id == id);
    let (node, src) = planet_entity(&s.doc, id)?;
    Ok(is_star(role(&s.doc, &node, src, primary, s.star_classes())))
}

/// The category of the anomaly on the planet whose entity is `node`, which refuses another.
pub(crate) fn anomaly_on<'s>(node: &Node, src: &'s [u8]) -> Option<&'s str> {
    read::scalar(node, keys::ANOMALY, src)
}

/// Refuse moving or copying ring world segment `body` on its own.
pub(crate) fn check_segment_stays(
    s: &Session,
    node: &Node,
    src: &[u8],
    body: u32,
) -> Result<(), OpError> {
    if ring_world::is_segment(&read::text(node, keys::PLANET_CLASS, src)) {
        return Err(OpError::refused(
            Message::new("errors.op.ring_segment").arg("body", named_entity(s, node, src, body)),
        ));
    }
    Ok(())
}

/// Whether planet `node` is a habitat: by its class, or the flag the game sets on one.
pub(crate) fn is_habitat(node: &Node, src: &[u8]) -> bool {
    is_habitat_class(&read::text(node, keys::PLANET_CLASS, src))
        || read::has_flag(node, src, HABITAT)
}

pub(crate) fn is_habitat_class(class: &str) -> bool {
    class == PC_HABITAT
}
