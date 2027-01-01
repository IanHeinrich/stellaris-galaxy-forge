//! What each technology unlocks: the buildings, ships, ship parts and other definitions across
//! `common/` that ask for it.

use std::collections::HashMap;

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
    /// The localisation keys its name may be under, the best first.
    pub(crate) names: Vec<String>,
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

/// Read without reporting what is wrong in the files: the registries that read these folders for
/// what is in them do that.
pub(crate) fn load(layout: &Layout) -> Unlocks {
    let mut unlocks = Unlocks::new();
    for (dir, kind) in DIRS {
        for (root, src) in ParsedDir::load(layout, dir, &mut Vec::new()).roots() {
            for node in root.children() {
                let named = |key| node.find(key, src)?.scalar_str(src);
                // Ship parts and sections write their key inside blocks that share one.
                let Some(key) = named("key").or_else(|| node.key_str(src)) else {
                    continue;
                };
                let unlock = Unlock {
                    kind,
                    names: names(key, kind, named("component_set")),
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
