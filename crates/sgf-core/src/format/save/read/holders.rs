//! Who holds a body, and what stands at it.

use crate::cst::Node;
use crate::document::Document;
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::table_rows::some_id;
use crate::keys;

/// What a planet's entity names of those who hold it.
#[derive(Clone, Copy)]
pub(crate) struct Holders {
    pub(crate) colony: Option<u32>,
    /// The colony's empire.
    pub(crate) owner: Option<u32>,
    /// The owner, an empire that occupies the colony, or the one whose station works the body.
    pub(crate) controller: Option<u32>,
    /// The fleet of the starbase or the orbital ring that orbits it.
    pub(crate) defence: Option<u32>,
    /// The fleet of the mining or research station that works it.
    pub(crate) station: Option<u32>,
}

impl Holders {
    /// Those of the planet whose entity is `node`.
    pub(crate) fn of(doc: &Document, node: &Node, src: &[u8]) -> Self {
        Self {
            colony: colony_of(doc, node, src),
            owner: some_id(node, keys::OWNER, src),
            controller: some_id(node, keys::CONTROLLER, src),
            defence: some_id(node, keys::ORBITAL_DEFENCE, src),
            station: some_id(node, keys::SHIPCLASS_ORBITAL_STATION, src),
        }
    }
}
