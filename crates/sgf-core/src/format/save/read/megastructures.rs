//! A `megastructures` row as it stands, the rows on a body, and the bypass types and planet flags
//! the rows bring.

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::megastructure;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Row, Table, row, rows, rows_containing};
use crate::format::save::planet_entity;
use crate::keys;
use crate::message::Message;
use crate::ops::OpError;
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;

/// The `megastructures` table.
pub(crate) const MEGASTRUCTURES: Table = Table::Entity(EntityKind::Megastructure);

/// The bypass types a row the editor adds or moves may stand for whatever the install says:
/// those tried in game. A type the install says is a gateway may be added, moved and deleted too.
pub const BYPASS_KINDS: [&str; 3] = [GATEWAY, RELAY, LGATE];
/// The bypass types a row the editor deletes may stand for: those whose row links nothing
/// but the row, or a gateway's or relay's partners.
pub const DELETED_BYPASS_KINDS: [&str; 4] = [GATEWAY, RELAY, LGATE, QUANTUM_CATAPULT];
pub(crate) const GATEWAY: &str = "gateway";
pub(crate) const RELAY: &str = "relay_bypass";
pub(crate) const LGATE: &str = "lgate";
pub(crate) const QUANTUM_CATAPULT: &str = "quantum_catapult";

/// Whether a row standing for a bypass of type `kind` can be added, moved or deleted: `kind` is
/// one of `tried`, or the install says it is a gateway.
pub(crate) fn takes_bypass(s: &Session, tried: &[&str], kind: &str) -> bool {
    tried.contains(&kind) || s.ring_world_types().is_gateway(kind)
}

/// The system flag a system needs for a bypass of type `kind` in it to work.
pub(crate) fn system_flag(kind: &str) -> Option<&'static str> {
    // The game links an L-Gate to the L-Cluster only in a system with the flag `lgate`.
    (kind == LGATE).then_some(LGATE)
}

/// The planet flag the game's habitat orbitals set on their body when they are spawned.
pub(crate) const HAS_ORBITAL: &str = "has_orbital";

/// Whether body `node` takes an orbital: it lacks [`HAS_ORBITAL`], as the game keeps one orbital
/// to a body and lets it share with any other megastructure.
pub(crate) fn takes_orbital(node: &Node, src: &[u8]) -> bool {
    !read::has_flag(node, src, HAS_ORBITAL)
}

/// Whether save body `body` takes an orbital, as [`takes_orbital`] says.
pub(crate) fn body_takes_orbital(doc: &Document, body: u32) -> Result<bool, OpError> {
    let (node, src) = planet_entity(doc, body)?;
    Ok(takes_orbital(&node, src))
}

/// The planet flags a built or ruined megastructure leaves on its body.
pub const BODY_FLAGS: [&str; 4] = [
    keys::HAS_MEGASTRUCTURE,
    keys::HAS_ARC_FURNACE,
    keys::RUINED_ORBITAL_RING_PLANET,
    HAS_ORBITAL,
];

/// The planet flags the game sets with `has_megastructure` on the body under a Galactic Hall,
/// and takes off with the Hall.
pub const HALL_FLAGS: [&str; 2] = [keys::MEGASTRUCTURE, keys::HAS_GALACTIC_HALL];

/// Whether body `body`, whose entry is `node`, names a row that holds it: a `megastructure` key,
/// whatever it names, or a list with the id of a live row on the body. 0.27.8 left ids of rows
/// it deleted or moved away in the list.
pub(crate) fn names_holder(
    doc: &Document,
    body: u32,
    node: &Node,
    src: &[u8],
) -> Result<bool, OpError> {
    let listed = read::ids(node, keys::MEGASTRUCTURES, src);
    Ok(node.find(keys::MEGASTRUCTURE, src).is_some()
        || (!listed.is_empty() && rows_on(doc, body)?.iter().any(|id| listed.contains(id))))
}

/// The live rows whose `planet` is body `body`, in table order.
pub(crate) fn rows_on(doc: &Document, body: u32) -> Result<Vec<u32>, OpError> {
    Ok(typed_rows_on(doc, body)?
        .into_iter()
        .map(|(id, _)| id)
        .collect())
}

/// The live rows whose `planet` is body `body`, each with its `type`, in table order.
pub(crate) fn typed_rows_on(doc: &Document, body: u32) -> Result<Vec<(u32, String)>, OpError> {
    // A row's planet is written in decimal, so a row without the body's digits is not on it.
    let digits = body.to_string();
    Ok(rows_containing(doc, MEGASTRUCTURES, digits.as_bytes())?
        .iter()
        .filter(|row| read::scalar_u32(&row.node, keys::PLANET, row.src) == Some(body))
        .map(|row| (row.id, read::text(&row.node, keys::TYPE, row.src)))
        .collect())
}

/// The live rows of system `system` tied to a body of `bodies` by their `planet`, each with the
/// body.
pub(crate) fn tied_in<'d>(
    doc: &'d Document,
    system: u32,
    bodies: &[u32],
) -> Result<Vec<(Row<'d>, u32)>, OpError> {
    Ok(rows(doc, MEGASTRUCTURES)?
        .into_iter()
        .filter_map(|row| {
            let body = read::scalar_u32(&row.node, keys::PLANET, row.src)?;
            (bodies.contains(&body) && read::origin(&row.node, row.src) == Some(system))
                .then_some((row, body))
        })
        .collect())
}

/// The live rows whose system and owner, as `coordinate.origin` and `owner` name them, `keep`
/// picks, each with its `type`, in table order.
pub(crate) fn typed_rows_where(
    doc: &Document,
    keep: impl Fn(Option<u32>, Option<u32>) -> bool,
) -> Result<Vec<(u32, String)>, OpError> {
    Ok(rows(doc, MEGASTRUCTURES)?
        .iter()
        .filter_map(|row| {
            let facts = megastructure::read(&row.node, row.src);
            keep(facts.origin, facts.owner).then_some((row.id, facts.kind))
        })
        .collect())
}

/// One live `megastructures` row and what it names.
#[derive(Debug, Clone)]
pub(crate) struct Tied {
    pub(crate) id: u32,
    pub(crate) anchor: Anchor,
    /// The `type`, such as `think_tank_3`.
    pub(crate) kind: String,
    /// `coordinate.origin`; `None` when the row names no system.
    pub(crate) system: Option<u32>,
    pub(crate) owner: Option<u32>,
    pub(crate) planet: Option<u32>,
    pub(crate) bypass: Option<u32>,
    /// `save_on_death=1`: the game logs the row in `dead_mega_structure` when it goes.
    pub(crate) save_on_death: bool,
}

/// Row `id` as the bytes now standing for it hold it; `None` when the save holds no such
/// row, holds its tombstone, or an op took it out.
pub(crate) fn read(doc: &Document, id: u32) -> Result<Option<Tied>, OpError> {
    let Some(row) = row(doc, MEGASTRUCTURES, id)? else {
        return Ok(None);
    };
    let facts = megastructure::read(&row.node, row.src);
    Ok(Some(Tied {
        id,
        anchor: row.anchor,
        kind: facts.kind,
        system: facts.origin,
        owner: facts.owner,
        planet: facts.planet,
        bypass: facts.bypass,
        save_on_death: read::scalar(&row.node, keys::SAVE_ON_DEATH, row.src) == Some("1"),
    }))
}

/// What refuses a colony's removal and a copy: a megastructure on or around the body, which is
/// a live row naming it. The body itself can name a row the save no longer holds, and then
/// refuses nothing. A habitat is a planet class with no megastructure entry of its own, so it
/// passes.
pub(crate) fn check_planet(
    s: &Session,
    planet: u32,
    refuse: impl Fn(Message) -> OpError,
) -> Result<(), OpError> {
    check_megastructures(&s.doc, planet, &[], refuse)
}

/// Refuse `planet` when a live row of `megastructures` other than those in `going` names it.
pub(crate) fn check_megastructures(
    doc: &Document,
    planet: u32,
    going: &[u32],
    refuse: impl Fn(Message) -> OpError,
) -> Result<(), OpError> {
    if rows_on(doc, planet)?.iter().any(|id| !going.contains(id)) {
        return Err(refuse(Message::new("errors.reason.holds_megastructure")));
    }
    Ok(())
}
