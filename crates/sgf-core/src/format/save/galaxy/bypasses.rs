//! Reading a save's `bypasses` table through the systems that own each bypass.

use crate::format::save::added::{each_row, readable_rows, row, rows, statements};
use std::collections::{HashMap, HashSet};

use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Row, Table};
use crate::format::save::alloc;
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::galaxy::{BypassLink, ProjectionError, Skipped, SystemNode};
use crate::projections::read;

/// The `natural_wormholes` table.
pub(crate) const NATURAL: Table = Table::Entity(EntityKind::Wormhole);

/// The bypass type of the one kind of natural wormhole that may be moved.
pub(crate) const WORMHOLE: &str = "wormhole";

/// Every link the `bypasses` rows give, from the bytes now standing for each, the rows ops
/// wrote included.
pub(super) fn extract(
    doc: &Document,
    systems: &HashMap<u32, SystemNode>,
    skipped: &mut Skipped,
) -> Vec<BypassLink> {
    let mut ends = Vec::new();
    each_row(doc, NATURAL, skipped, |row, _| {
        ends.extend(end(&row.node, row.src));
    });
    let mut rows = Vec::new();
    each_row(doc, Table::Bypass, skipped, |row, _| {
        rows.push(bypass(row.id, &row.node, row.src));
    });
    links(&rows, &owners(systems, ends))
}

/// What one `bypasses` row says that the links are read from.
#[derive(Default)]
struct Bypass {
    id: u32,
    kind: String,
    active: bool,
    linked_to: Option<u32>,
}

fn bypass(id: u32, node: &Node, src: &[u8]) -> Bypass {
    Bypass {
        id,
        kind: read::scalar(node, keys::TYPE, src)
            .unwrap_or_default()
            .to_owned(),
        active: read::scalar(node, keys::ACTIVE, src) == Some("yes"),
        linked_to: read::scalar_u32(node, keys::LINKED_TO, src),
    }
}

/// A `natural_wormholes` row's bypass and the system it stands in.
fn end(node: &Node, src: &[u8]) -> Option<(u32, u32)> {
    Some((
        read::scalar_u32(node, keys::BYPASS, src)?,
        read::origin(node, src)?,
    ))
}

fn links(rows: &[Bypass], owner: &HashMap<u32, u32>) -> Vec<BypassLink> {
    let mut links = Vec::new();
    let mut paired: HashSet<(u32, u32)> = HashSet::new();
    for row in rows {
        let Some(&system) = owner.get(&row.id) else {
            continue;
        };
        let link = match row.kind.as_str() {
            "wormhole" => {
                let Some(linked_to) = row.linked_to else {
                    continue;
                };
                if !paired.insert((row.id.min(linked_to), row.id.max(linked_to))) {
                    continue;
                }
                let Some(&other) = owner.get(&linked_to) else {
                    continue;
                };
                BypassLink::Wormhole {
                    a: system,
                    b: other,
                }
            }
            "gateway" => BypassLink::Gateway {
                system,
                active: row.active,
            },
            "lgate" => BypassLink::LGate { system },
            kind => BypassLink::Other {
                system,
                kind: kind.to_owned(),
            },
        };
        links.push(link);
    }
    links
}

/// Bypass id → owning system: the systems' own `bypasses` lists first, then the wormhole
/// `ends`, each a natural wormhole's bypass and its `coordinate.origin`.
fn owners(
    systems: &HashMap<u32, SystemNode>,
    ends: impl IntoIterator<Item = (u32, u32)>,
) -> HashMap<u32, u32> {
    let mut owner: HashMap<u32, u32> = HashMap::new();
    for system in systems.values() {
        for &bypass in &system.bypass_ids {
            owner.entry(bypass).or_insert(system.id);
        }
    }
    for (bypass, origin) in ends {
        owner.entry(bypass).or_insert(origin);
    }
    owner
}

/// One `natural_wormholes` entry as the bytes now standing for it hold it.
#[derive(Debug, Clone)]
pub(crate) struct NaturalWormhole {
    pub(crate) id: u32,
    pub(crate) anchor: Anchor,
    pub(crate) bypass: u32,
    /// Its bypass's `type`: `wormhole`, `shroud_tunnel`, or empty when the save holds no
    /// such bypass.
    pub(crate) kind: String,
    /// `coordinate.origin`.
    pub(crate) system: u32,
    /// Its bypass's `linked_to`: the bypass of the other end of a wormhole.
    pub(crate) linked_to: Option<u32>,
    /// The system its bypass's `linked_to` stands in: the other end of a wormhole.
    pub(crate) partner: Option<u32>,
    /// `coordinate` x/y, relative to the system's centre.
    pub(crate) at: (f64, f64),
}

/// Every entry of `natural_wormholes` that names its bypass, its system and its point, in
/// file order, the entries ops wrote included. One that can't be read refuses them all, because
/// an edit can't tell which system it stands in.
pub(crate) fn natural_wormholes(
    doc: &Document,
    systems: &HashMap<u32, SystemNode>,
) -> Result<Vec<NaturalWormhole>, ProjectionError> {
    Ok(joined(
        &rows(doc, NATURAL)?,
        &rows(doc, Table::Bypass)?,
        systems,
    ))
}

/// The [`natural_wormholes`] whose entries can be read.
pub(crate) fn readable_wormholes(
    doc: &Document,
    systems: &HashMap<u32, SystemNode>,
    skipped: &mut Skipped,
) -> Vec<NaturalWormhole> {
    let naturals = readable_rows(doc, NATURAL, skipped);
    joined(
        &naturals,
        &readable_rows(doc, Table::Bypass, skipped),
        systems,
    )
}

/// The wormholes the rows `naturals` hold, each with what its row of `bypasses` says.
fn joined(
    naturals: &[Row],
    bypasses: &[Row],
    systems: &HashMap<u32, SystemNode>,
) -> Vec<NaturalWormhole> {
    let owner = owners(
        systems,
        naturals.iter().filter_map(|row| end(&row.node, row.src)),
    );
    let bypasses: HashMap<u32, Bypass> = bypasses
        .iter()
        .map(|row| (row.id, bypass(row.id, &row.node, row.src)))
        .collect();
    let mut found = Vec::new();
    for row in naturals {
        let (Some((bypass, system)), Ok(at)) = (
            end(&row.node, row.src),
            read::coordinate(&row.node, row.src),
        ) else {
            continue;
        };
        let table = bypasses.get(&bypass);
        let linked_to = table.and_then(|b| b.linked_to);
        found.push(NaturalWormhole {
            id: row.id,
            anchor: row.anchor,
            bypass,
            kind: table.map(|b| b.kind.clone()).unwrap_or_default(),
            system,
            linked_to,
            partner: linked_to.and_then(|linked| owner.get(&linked).copied()),
            at,
        });
    }
    found
}

/// A live `bypasses` row in a slot another live row holds: see [`shared_slots`].
#[derive(Debug, Clone)]
pub(crate) struct SharedSlot {
    pub(crate) id: u32,
    /// Its `type`.
    pub(crate) kind: String,
    /// The system it stands in: its natural wormhole's origin, or the system listing it.
    pub(crate) system: Option<u32>,
    /// Its `linked_to`: the bypass of the other end of a wormhole.
    pub(crate) linked_to: Option<u32>,
    /// The system its `linked_to` stands in.
    pub(crate) partner: Option<u32>,
}

/// The live `bypasses` rows that share a slot with a live row the game wrote, in id order.
/// The lowest id in a shared slot is the game's, and every other one is not. Rows are
/// parsed only once two share a slot.
pub(crate) fn shared_slots(
    doc: &Document,
    systems: &HashMap<u32, SystemNode>,
) -> Result<Vec<SharedSlot>, ProjectionError> {
    let ids = statements(doc, Table::Bypass)?
        .into_iter()
        .map(|(id, _)| id);
    let mut found = Vec::new();
    for ids in alloc::shared_slots(ids) {
        let mut live = Vec::new();
        for id in ids {
            // One that can't be read fills the slot all the same.
            match row(doc, Table::Bypass, id) {
                Ok(Some(row)) => live.push(bypass(id, &row.node, row.src)),
                Ok(None) => {}
                Err(_) => live.push(Bypass {
                    id,
                    ..Bypass::default()
                }),
            }
        }
        live.sort_unstable_by_key(|row| row.id);
        found.extend(live.into_iter().skip(1));
    }
    if found.is_empty() {
        return Ok(Vec::new());
    }
    found.sort_unstable_by_key(|row| row.id);
    let ends = readable_rows(doc, NATURAL, &mut Skipped::default())
        .iter()
        .filter_map(|row| end(&row.node, row.src))
        .collect::<Vec<_>>();
    let owner = owners(systems, ends);
    Ok(found
        .into_iter()
        .map(|row| SharedSlot {
            id: row.id,
            system: owner.get(&row.id).copied(),
            partner: row.linked_to.and_then(|linked| owner.get(&linked).copied()),
            linked_to: row.linked_to,
            kind: row.kind,
        })
        .collect())
}
