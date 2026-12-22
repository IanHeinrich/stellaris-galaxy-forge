//! The leaders an empire may hire, and what the save says of a new one.

use std::collections::HashSet;

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::leader::{PLANET, SHIP, carrier, date, died, owned_text, row, view};
use crate::entity::facts::{other, reference, table_entry};
use crate::entity::views::{EntityAddr, EntityKind};
use crate::format::save::write::flags::today;
use crate::format::save::{entity_at, writes_background_stratum};
use crate::keys;
use crate::ops::SavedTable;
use crate::overlay::Anchor;
use crate::projections::read;
use crate::views::leader_roster::{
    LeaderBackground, LeaderCandidates, NewLeaderDefaults, NewLeaderOrigin, OriginPops,
};

/// The list of the leaders the country `node` may hire, which the game leaves out when empty.
pub(crate) fn pool<'n>(node: &'n Node, src: &[u8]) -> Option<&'n Node> {
    node.find(keys::MODULES, src)?
        .find(keys::STANDARD_LEADER_MODULE, src)?
        .find(keys::LEADERS, src)
}

/// The living leaders in the pool of the country `node`, in file order.
pub(crate) fn candidates(doc: &Document, node: &Node, src: &[u8]) -> LeaderCandidates {
    let today = today(doc).ok();
    let listed = pool(node, src).map(Node::children).unwrap_or_default();
    let (leaders, added): (Vec<_>, Vec<_>) = listed
        .iter()
        .filter_map(|item| item.scalar_str(src)?.parse().ok())
        .filter_map(|id| {
            let found = row(doc, SavedTable::Leader, id).filter(|l| !died(&l.node, l.src))?;
            let added = date(&found.node, keys::DATE_ADDED, found.src);
            Some((view(doc, id, &found.node, found.src, today), added))
        })
        .unzip();
    LeaderCandidates {
        leaders,
        rolled: added.into_iter().flatten().max(),
    }
}

/// What the save says of a new leader of the country `node`; `None` for a country with no
/// `owned_leaders`, or whose species the save does not hold.
pub(crate) fn defaults(doc: &Document, node: &Node, src: &[u8]) -> Option<NewLeaderDefaults> {
    node.find(keys::OWNED_LEADERS, src)?;
    let ruler = reference(node, keys::RULER, src).and_then(|id| row(doc, SavedTable::Leader, id));
    let of_ruler = |key| ruler.as_ref().and_then(|r| owned_text(&r.node, key, r.src));
    let species = reference(node, keys::FOUNDER_SPECIES_REF, src)
        .or_else(|| of_ruler(keys::SPECIES)?.parse().ok())?;
    let (row, text) = species_row(doc, species)?;
    let capital = reference(node, keys::CAPITAL, src);
    Some(NewLeaderDefaults {
        species,
        portrait: read::text(&row, keys::PORTRAIT, text),
        name_list: owned_text(&row, keys::NAME_LIST, text),
        gender: owned_text(&row, keys::GENDER, text),
        ethic: of_ruler(keys::ETHIC),
        background: capital.and_then(|colony| background(doc, colony)),
        stratum: writes_background_stratum(doc),
    })
}

/// The planet or the arkship colony `colony` is on.
fn background(doc: &Document, colony: u32) -> Option<LeaderBackground> {
    let (kind, id) = carrier(doc, colony)?;
    match kind.as_str() {
        PLANET => Some(LeaderBackground::Planet { planet: id }),
        SHIP => Some(LeaderBackground::Ship { ship: id }),
        _ => None,
    }
}

/// Row `id` of `species_db`, which no op adds to.
pub(crate) fn species_row(doc: &Document, id: u32) -> Option<(Node, &[u8])> {
    let entity = doc.index().entity(keys::SPECIES_DB, u64::from(id))?;
    entity_at(doc, Anchor::Original(entity.stmt)).ok()?
}

/// Where a new leader of the country `node` comes from; `None` where it has no [`defaults`].
pub(crate) fn origin(doc: &Document, node: &Node, src: &[u8]) -> Option<NewLeaderOrigin> {
    let defaults = defaults(doc, node, src)?;
    let (row, text) = species_row(doc, defaults.species)?;
    let traits = row.find(keys::TRAITS, text);
    let species_traits = traits
        .into_iter()
        .flat_map(|traits| traits.find_all(keys::TRAIT, text))
        .filter_map(|line| Some(line.scalar_str(text)?.to_owned()))
        .collect();
    let controlled: HashSet<u32> = read::ids(node, keys::CONTROLLED_COLONIES, src)
        .into_iter()
        .collect();
    // In a 4.x save, the only one with colonies, `owned_planets` lists colonies.
    let pops = read::ids(node, keys::OWNED_PLANETS, src)
        .into_iter()
        .filter(|colony| controlled.contains(colony))
        .flat_map(|colony| pops(doc, colony, defaults.species))
        .collect();
    Some(NewLeaderOrigin {
        species_class: owned_text(&row, keys::CLASS, text),
        species_traits,
        pops,
        defaults,
    })
}

/// The groups of `species`' pops on colony `id`, in the order it lists them.
fn pops(doc: &Document, id: u32, species: u32) -> Vec<OriginPops> {
    let Some((colony, src)) = other(doc, EntityAddr::new(EntityKind::Colony, id)) else {
        return Vec::new();
    };
    let groups: Vec<_> = read::ids(&colony, keys::POP_GROUPS, src)
        .into_iter()
        .filter_map(|id| {
            let (group, src) = other(doc, EntityAddr::new(EntityKind::PopGroup, id))?;
            let of = reference(group.find(keys::KEY, src)?, keys::SPECIES, src);
            (of == Some(species)).then_some((id, group, src))
        })
        .collect();
    if groups.is_empty() {
        return Vec::new();
    }
    // `(pop group, job, pops)`, for the jobs that have any.
    let mut worked = Vec::new();
    for id in read::ids(&colony, keys::POP_JOBS, src) {
        let Some((job, src)) = table_entry(doc, keys::POP_JOBS, id) else {
            continue;
        };
        let Some(kind) = owned_text(&job, keys::TYPE, src) else {
            continue;
        };
        let groups = job.find(keys::POP_GROUPS, src);
        for group in groups.map(Node::children).unwrap_or_default() {
            if let Some(id) = reference(group, keys::POP_GROUP, src) {
                let pops = read::scalar_f64(group, keys::AMOUNT, src).unwrap_or_default();
                worked.push((id, kind.clone(), pops));
            }
        }
    }
    let background = background(doc, id);
    groups
        .into_iter()
        .filter_map(|(id, group, src)| {
            let key = group.find(keys::KEY, src)?;
            let size = read::scalar_f64(&group, keys::SIZE, src).unwrap_or_default();
            let jobs = worked.iter().filter(|(of, ..)| *of == id);
            Some(OriginPops {
                background,
                stratum: owned_text(key, keys::CATEGORY, src),
                size,
                ethics: ethics(&group, key, src, size),
                jobs: jobs.map(|(_, job, pops)| (job.clone(), *pops)).collect(),
            })
        })
        .collect()
}

/// The ethics the pops of `group` hold. A save before 4.5 has one group for each, which its
/// `key` names; a later one lists them beside the pops that hold each.
fn ethics(group: &Node, key: &Node, src: &[u8], size: f64) -> Vec<(String, f64)> {
    if let Some(ethic) = key
        .find(keys::ETHOS, src)
        .and_then(|ethos| owned_text(ethos, keys::ETHIC, src))
    {
        return vec![(ethic, size)];
    }
    let Some(ethos) = group.find(keys::ETHOS, src) else {
        return Vec::new();
    };
    let listed = |key| ethos.find(key, src).map(Node::children).unwrap_or_default();
    listed(keys::ETHICS)
        .iter()
        .zip(listed(keys::POPS))
        .filter_map(|(ethic, pops)| {
            Some((
                ethic.scalar_str(src)?.to_owned(),
                pops.scalar_str(src)?.parse().ok()?,
            ))
        })
        .collect()
}
