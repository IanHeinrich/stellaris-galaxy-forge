//! What each technology unlocks: the buildings, ships, ship parts and other definitions across
//! `common/` that ask for it.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sgf_core::cst::Node;
use ts_rs::TS;

use crate::install::layers::Layout;
use crate::install::script::ParsedDir;
use crate::registries::technologies::groups;

/// What a technology unlocks, by the technology.
pub(crate) type Unlocks = HashMap<String, Vec<Unlock>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unlock {
    pub(crate) kind: UnlockKind,
    /// The key it is defined by.
    pub(crate) key: String,
    /// The icon its definition names, as it writes it.
    pub(crate) icon: Option<String>,
    /// What sort of ship part it is, for one of the base game's.
    pub(crate) part: Option<ShipPartSort>,
    /// The localisation keys its name may be under, the best first.
    pub(crate) names: Vec<String>,
}

/// The sorts of ship part, as the ship designer and the game's wiki divide them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ShipPartSort {
    Weapon,
    Utility,
    /// One of a set every ship has one of, such as its reactor or its thrusters.
    Core,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum UnlockKind {
    Ship,
    ShipPart,
    ShipSection,
    Building,
    District,
    Zone,
    Megastructure,
    Starbase,
    Army,
    Edict,
    Decision,
    Policy,
    AscensionPerk,
    Resource,
    Bombardment,
    Job,
    Relic,
    Trait,
}

/// The folders whose definitions can ask for a technology, with what each holds.
pub(crate) const DIRS: [(&str, UnlockKind); 21] = [
    ("common/ship_sizes", UnlockKind::Ship),
    ("common/buildings", UnlockKind::Building),
    ("common/districts", UnlockKind::District),
    ("common/zones", UnlockKind::Zone),
    ("common/megastructures", UnlockKind::Megastructure),
    ("common/component_templates", UnlockKind::ShipPart),
    ("common/section_templates", UnlockKind::ShipSection),
    ("common/starbase_levels", UnlockKind::Starbase),
    ("common/starbase_buildings", UnlockKind::Starbase),
    ("common/starbase_modules", UnlockKind::Starbase),
    ("common/armies", UnlockKind::Army),
    ("common/edicts", UnlockKind::Edict),
    ("common/decisions", UnlockKind::Decision),
    ("common/policies", UnlockKind::Policy),
    ("common/ascension_perks", UnlockKind::AscensionPerk),
    ("common/strategic_resources", UnlockKind::Resource),
    ("common/deposits", UnlockKind::Resource),
    ("common/bombardment_stances", UnlockKind::Bombardment),
    ("common/pop_jobs", UnlockKind::Job),
    ("common/relics", UnlockKind::Relic),
    ("common/traits", UnlockKind::Trait),
];

/// The folder of the sets ship parts come in.
pub(crate) const PART_SETS: &str = "common/component_sets";

/// Read without reporting what is wrong in the files: the registries that read these folders for
/// what is in them do that.
pub(crate) fn load(layout: &Layout) -> Unlocks {
    let mut unlocks = Unlocks::new();
    let core = core_sets(layout);
    for (dir, kind) in DIRS {
        for (file, root, src) in ParsedDir::load(layout, dir, &mut Vec::new()).files() {
            let own = layout.mod_of(file).is_none();
            for node in root.children() {
                let named = |key| node.find(key, src)?.scalar_str(src);
                // Ship parts and sections write their key inside blocks that share one.
                let Some(key) = named("key").or_else(|| node.key_str(src)) else {
                    continue;
                };
                let set = named("component_set");
                let is_core = set.is_some_and(|set| core.contains(set));
                let unlock = Unlock {
                    kind,
                    key: key.to_owned(),
                    icon: named("icon").map(str::to_owned),
                    part: (own && kind == UnlockKind::ShipPart).then(|| match node.key_str(src) {
                        _ if is_core => ShipPartSort::Core,
                        Some("utility_component_template") => ShipPartSort::Utility,
                        _ => ShipPartSort::Weapon,
                    }),
                    // A core set is called "Thrusters", whichever of them this is.
                    names: names(key, kind, set.filter(|_| !is_core)),
                };
                let asked = (groups(node, src).into_iter().flatten())
                    .chain(placed_with(node, kind, src).map(str::to_owned));
                for technology in asked {
                    let held = unlocks.entry(technology).or_default();
                    if !held.contains(&unlock) {
                        held.push(unlock.clone());
                    }
                }
            }
        }
    }
    unlocks
}

/// The sets every ship has one part of.
fn core_sets(layout: &Layout) -> HashSet<String> {
    let mut sets = HashSet::new();
    for (root, src) in ParsedDir::load(layout, PART_SETS, &mut Vec::new()).roots() {
        for node in root.children() {
            let said = |key| node.find(key, src)?.scalar_str(src);
            if said("required_component_set") == Some("yes") {
                sets.extend(said("key").map(str::to_owned));
            }
        }
    }
    sets
}

/// The technology that lets an empire place the megastructure `node`, for one that asks for it in
/// its `potential`, as a hyper relay does. A later stage's is left out: it is no new thing.
fn placed_with<'s>(node: &Node, kind: UnlockKind, src: &'s [u8]) -> Option<&'s str> {
    if kind != UnlockKind::Megastructure || node.find("upgrade_from", src).is_some() {
        return None;
    }
    (node.find("potential", src)?.find("has_technology", src)?).scalar_str(src)
}

fn names(key: &str, kind: UnlockKind, set: Option<&str>) -> Vec<String> {
    let prefixed = match kind {
        // A part comes in sizes, and its set has the name they share.
        UnlockKind::ShipPart => return set.into_iter().chain([key]).map(str::to_owned).collect(),
        UnlockKind::Edict => "edict_",
        UnlockKind::Policy => "policy_",
        UnlockKind::Starbase => "sm_",
        UnlockKind::Job => "job_",
        _ => "",
    };
    let mut names = vec![key.to_owned(), format!("{key}_name")];
    if !prefixed.is_empty() {
        names.push(format!("{prefixed}{key}"));
    }
    names
}
