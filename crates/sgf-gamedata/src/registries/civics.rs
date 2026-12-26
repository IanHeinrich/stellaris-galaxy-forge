//! `common/governments/civics`: the civics and origins of an empire, in definition order, with
//! what each asks of the empire.

use std::path::PathBuf;
use std::sync::Arc;

use sgf_core::cst::Node;

use crate::Diagnostic;
use crate::condition::Condition;
use crate::empires::requirements::{Holding, Requirement};
use crate::install::layers::Layout;
use crate::install::script::{Def, Variables};
use crate::registries::council_positions::CIVICS_DIR;
use crate::registries::registry::{self, FromDef, InOrder};

pub type Civics = InOrder<CivicDef>;

const CORPORATE: &str = "auth_corporate";
const GESTALT: [&str; 3] = [
    "ethic_gestalt_consciousness",
    "auth_hive_mind",
    "auth_machine_intelligence",
];
/// What the game reads from a civic only as it sets an empire up.
pub const START_ONLY: [&str; 9] = [
    "traits",
    "soft_traits",
    "flags",
    "has_secondary_species",
    "homeworld",
    "starting_colony",
    "habitability_preference",
    "non_colonizable_planet_class_neighbor",
    "initializers",
];

#[derive(Debug, Clone, PartialEq)]
pub struct CivicDef {
    pub key: String,
    pub is_origin: bool,
    /// A texture path or a `GFX_` sprite; `None` for one drawn from the file named after it.
    pub icon: Option<String>,
    /// What it asks of an empire: its `potential` and `possible`, all of which must hold.
    pub requirements: Vec<Requirement>,
    /// `playable`: the DLC the game lists it with.
    pub playable: Condition,
    /// Whether the game keeps a reform from adding it, or lets one only swap it for its
    /// `alternate_civic_version`.
    pub locked: bool,
    /// Whether part of what it does happens only as an empire is set up.
    pub start_effects: bool,
    /// The localisation keys of its effects and its penalties.
    pub effect_texts: Vec<String>,
    pub modifiers: Vec<(String, f64)>,
    /// The definition file it was read from.
    pub source: PathBuf,
}

impl CivicDef {
    /// Whether only a megacorporation meets its requirements.
    pub fn corporate(&self) -> bool {
        self.asks_for(Holding::Authority, &[CORPORATE])
    }

    /// Whether only a hive mind or a machine intelligence does.
    pub fn gestalt(&self) -> bool {
        self.asks_for(Holding::Ethics, &GESTALT) || self.asks_for(Holding::Authority, &GESTALT)
    }

    fn asks_for(&self, what: Holding, keys: &[&str]) -> bool {
        self.requirements
            .iter()
            .any(|requirement| requirement.asks_for(what, keys))
    }
}

impl FromDef for CivicDef {
    const DIR: &'static str = CIVICS_DIR;

    fn read(key: String, def: &Def) -> Self {
        let block = |key: &str| def.node.find(key, &def.src);
        let blocks = |key: &'static str| def.node.find_all(key, &def.src);
        let named = |key: &str| def.scalar(key).map(str::to_owned);
        Self {
            is_origin: def.flag("is_origin"),
            icon: named("icon"),
            requirements: ["potential", "possible"]
                .into_iter()
                .flat_map(blocks)
                .flat_map(|block| Requirement::all_of(block, &def.src))
                .collect(),
            playable: Condition::All(
                blocks("playable")
                    .map(|block| Condition::of_def(block, def))
                    .collect(),
            ),
            locked: locked(def),
            start_effects: START_ONLY.into_iter().any(|key| block(key).is_some()),
            effect_texts: ["description", "negative_description"]
                .into_iter()
                .filter_map(named)
                .collect(),
            modifiers: match def.flag("hide_modifiers") {
                true => Vec::new(),
                false => blocks("modifier")
                    .flat_map(|lines| def.numbers(lines))
                    .collect(),
            },
            source: def.file.clone(),
            key,
        }
    }
}

/// `modification = no`, or an `add` that holds only for an empire with the civic it swaps with.
fn locked(def: &Def) -> bool {
    let Some(modification) = def.node.find("modification", &def.src) else {
        return false;
    };
    if let Some(answer) = modification.scalar_str(&def.src) {
        return answer == "no";
    }
    let twin = def.scalar("alternate_civic_version");
    modification
        .find("add", &def.src)
        .is_some_and(|add| twin.is_some_and(|twin| asks_for_civic(add, twin, &def.src)))
}

fn asks_for_civic(node: &Node, civic: &str, src: &[u8]) -> bool {
    node.children().iter().any(|child| {
        child.key_str(src) == Some("has_civic") && child.scalar_str(src) == Some(civic)
            || asks_for_civic(child, civic, src)
    })
}

/// The council seats read the same folder first, and report what is wrong in it.
pub(crate) fn load(layout: &Layout, globals: &Arc<Variables>) -> Civics {
    let mut reported: Vec<Diagnostic> = Vec::new();
    registry::load_in_order(layout, globals, &mut reported)
}
