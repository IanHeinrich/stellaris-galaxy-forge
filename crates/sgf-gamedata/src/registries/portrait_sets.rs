//! `common/portrait_sets`: the portraits a species of each class can have.

use std::sync::Arc;

use crate::Diagnostic;
use crate::install::layers::Layout;
use crate::install::script::{self, Def, Variables, list_items};
use crate::registries::registry::{self, FromDef, Registry};
use crate::registries::species_classes::SpeciesClassDef;

pub type PortraitSets = Registry<PortraitSetDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortraitSetDef {
    pub species_class: Option<String>,
    /// The portraits, or groups of them, a rolled species can have in any game.
    pub portraits: Vec<String>,
    /// Those it can have on a condition, such as a DLC.
    pub conditional: Vec<String>,
}

impl FromDef for PortraitSetDef {
    const DIR: &'static str = "common/portrait_sets";

    fn read(_key: String, def: &Def) -> Self {
        let mut portraits = list_items(&def.node, "portraits", &def.src);
        let mut conditional = Vec::new();
        for block in def.node.find_all("conditional_portraits", &def.src) {
            let when = block.find("randomizable", &def.src);
            let listed = list_items(block, "portraits", &def.src);
            match when.map(|when| when.scalar_str(&def.src)) {
                None | Some(Some("yes")) => portraits.extend(listed),
                Some(Some("no")) => {}
                Some(_) => conditional.extend(listed),
            }
        }
        let unrolled = list_items(&def.node, "non_randomized_portraits", &def.src);
        portraits.retain(|name| !unrolled.contains(name));
        conditional.retain(|name| !unrolled.contains(name));
        Self {
            species_class: def.scalar("species_class").map(str::to_owned),
            portraits,
            conditional,
        }
    }
}

/// Every portrait set, with a diagnostic for one of no class, and for finding none at all when a
/// species class then has no portraits. One can list its own, as those of an earlier game or of a
/// mod may.
pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> PortraitSets {
    let defs = script::parse_dir(layout, PortraitSetDef::DIR, globals, diagnostics);
    let sets: PortraitSets = registry::from_defs(&defs);
    for (key, set) in sets.entries() {
        if set.species_class.is_none() {
            diagnostics.push(Diagnostic::Unreadable {
                file: defs[key].file.clone(),
                reason: format!("portrait set {key} has no species_class"),
            });
        }
    }
    let bare = || {
        let classes = script::parse_dir(layout, SpeciesClassDef::DIR, globals, &mut Vec::new());
        let lists = |def: &Def| def.node.find("portraits", &def.src).is_some();
        classes.values().any(|class| !lists(class))
    };
    if sets.is_empty() && bare() {
        diagnostics.push(Diagnostic::Unreadable {
            file: layout.install.join(PortraitSetDef::DIR),
            reason: "no portrait sets found".to_owned(),
        });
    }
    sets
}

/// The portraits a rolled species of `class` can have, those on a condition only when it has no
/// others.
pub(crate) fn of_class<'a>(sets: &'a PortraitSets, class: &str) -> Vec<&'a str> {
    let theirs = || (sets.iter()).filter(|set| set.species_class.as_deref() == Some(class));
    let mut names: Vec<&str> = theirs()
        .flat_map(|set| &set.portraits)
        .map(String::as_str)
        .collect();
    if names.is_empty() {
        names.extend(
            theirs()
                .flat_map(|set| &set.conditional)
                .map(String::as_str),
        );
    }
    names
}
