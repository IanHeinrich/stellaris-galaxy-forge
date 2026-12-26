//! One nebula of the graph: the cloud, the systems it holds and the geometry of both.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::projections::galaxy::{SystemNode, display_template};
use crate::projections::name::NameTemplate;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Nebula {
    pub name: NameTemplate,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub systems: Vec<u32>,
    /// How many of a save nebula's members are turbulent, read from their modifiers;
    /// `None` for a scenario, whose members carry none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub turbulence: Option<Turbulence>,
    /// The first of its position and radius that gives no number, as
    /// [`SystemNode::position_unread`].
    #[serde(skip)]
    #[ts(skip)]
    pub unread: Option<String>,
    /// The parts of a save's nebula that can't be read; none for a scenario.
    #[serde(skip)]
    #[ts(skip)]
    pub unplaced: UnreadExtent,
    /// The members of a save's nebula whose lines can't be read; none for a scenario.
    #[serde(skip)]
    #[ts(skip)]
    pub unread_members: UnreadMembers,
}

/// Why a save's nebula has no centre or no radius that can be read. Nobody knows what it covers
/// then, so its members stay as they are listed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnreadExtent {
    pub centre: Option<String>,
    pub radius: Option<String>,
}

/// What the member lines of a save's nebula leave open where they can't be read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnreadMembers {
    /// A line gives no id, so any system may be the member.
    pub any: bool,
    /// The systems whose ids stand behind an `=` without a key, which may have been a member's.
    pub these: Vec<u32>,
}

impl UnreadMembers {
    /// Whether system `id` may be one of them.
    pub(crate) fn may_hold(&self, id: u32) -> bool {
        self.any || self.these.contains(&id)
    }
}

/// Whether all, some or none of a nebula's members are turbulent. A nebula with no
/// members is `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Turbulence {
    None,
    Some,
    All,
}

impl Nebula {
    /// Whether the document says where the nebula stands and how far it reaches.
    pub fn knows_extent(&self) -> bool {
        self.unplaced.centre.is_none() && self.unplaced.radius.is_none()
    }

    /// See [`display_template`].
    pub fn display_name(&self) -> String {
        display_template(&self.name)
    }
}

/// Fill each nebula's member list with the systems its radius covers, nearest nebula
/// first, as a document that stores no member lists needs. Systems are listed ascending.
pub(super) fn fill_by_radius(nebulae: &mut [Nebula], systems: &HashMap<u32, SystemNode>) {
    let mut ids: Vec<u32> = systems.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        let system = &systems[&id];
        if let Some(i) = nearest_covering(nebulae, system.x, system.y) {
            nebulae[i].systems.push(id);
        }
    }
}

/// Whether the nebula's radius reaches the point. One whose place can't be read reaches none.
pub(crate) fn covers(nebula: &Nebula, x: f64, y: f64) -> bool {
    nebula.knows_extent() && (x - nebula.x).hypot(y - nebula.y) <= nebula.radius
}

/// The nebula whose centre is nearest the point among those covering it.
pub(crate) fn nearest_covering(nebulae: &[Nebula], x: f64, y: f64) -> Option<usize> {
    nearest(nebulae.iter().enumerate(), x, y)
}

/// The same over the list an op is planning, in which a gap is a nebula it erases.
pub(crate) fn nearest_prospective(nebulae: &[Option<Nebula>], x: f64, y: f64) -> Option<usize> {
    nearest(
        nebulae
            .iter()
            .enumerate()
            .filter_map(|(i, n)| Some((i, n.as_ref()?))),
        x,
        y,
    )
}

fn nearest<'a>(
    candidates: impl Iterator<Item = (usize, &'a Nebula)>,
    x: f64,
    y: f64,
) -> Option<usize> {
    candidates
        .filter(|(_, n)| covers(n, x, y))
        .min_by(|(_, a), (_, b)| {
            let da = (x - a.x).hypot(y - a.y);
            let db = (x - b.x).hypot(y - b.y);
            da.total_cmp(&db)
        })
        .map(|(i, _)| i)
}

/// Set each nebula's turbulence from its members' as `systems` holds them. Returns the
/// nebulae whose turbulence changed.
pub(super) fn set_turbulence(
    nebulae: &mut [Nebula],
    systems: &HashMap<u32, SystemNode>,
) -> Vec<usize> {
    let mut changed = Vec::new();
    for (i, nebula) in nebulae.iter_mut().enumerate() {
        let members = || nebula.systems.iter().filter_map(|id| systems.get(id));
        let turbulent = members().filter(|s| s.turbulent).count();
        let turbulence = Some(match turbulent {
            0 => Turbulence::None,
            n if n == members().count() => Turbulence::All,
            _ => Turbulence::Some,
        });
        if nebula.turbulence != turbulence {
            nebula.turbulence = turbulence;
            changed.push(i);
        }
    }
    changed
}

/// Drop each nebula's members `systems` does not hold and point each system at the nebula
/// listing it (the last one in file order wins). Returns the systems whose membership
/// changed, ascending.
pub(super) fn assign(systems: &mut HashMap<u32, SystemNode>, nebulae: &mut [Nebula]) -> Vec<u32> {
    let mut listed: HashMap<u32, usize> = HashMap::new();
    for (i, nebula) in nebulae.iter_mut().enumerate() {
        nebula.systems.retain(|id| systems.contains_key(id));
        for &id in &nebula.systems {
            listed.insert(id, i);
        }
    }
    let mut changed = Vec::new();
    for system in systems.values_mut() {
        let nebula = listed.get(&system.id).copied();
        if system.nebula != nebula {
            system.nebula = nebula;
            changed.push(system.id);
        }
    }
    changed.sort_unstable();
    changed
}
