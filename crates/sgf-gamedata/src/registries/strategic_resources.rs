//! `common/strategic_resources`: what an empire can store, in the order the files define it,
//! which is the order a save lists an empire's stored amounts in.

use std::path::PathBuf;
use std::sync::Arc;

use crate::Diagnostic;
use crate::install::layers::Layout;
use crate::install::script::{Def, ParsedDir, Variables};
use crate::registries::registry::{self, FromDef, InOrder};

pub type StrategicResources = InOrder<StrategicResourceDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct StrategicResourceDef {
    pub key: String,
    /// `max`: how much an empire can store before what raises it; `None` for no limit.
    pub max: Option<f64>,
    /// The definition file it was read from.
    pub source: PathBuf,
    /// Whether the base game defines it, a mod's file having won it or not.
    pub base_game: bool,
}

impl FromDef for StrategicResourceDef {
    const DIR: &'static str = "common/strategic_resources";

    fn read(key: String, def: &Def) -> Self {
        Self {
            key,
            max: def.number("max"),
            source: def.file.clone(),
            base_game: false,
        }
    }
}

pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> StrategicResources {
    let dir = ParsedDir::load(layout, StrategicResourceDef::DIR, diagnostics);
    let own = dir.vanilla_keys(layout);
    let mut resources: StrategicResources = registry::in_order(dir, globals, diagnostics);
    for def in resources.iter_mut() {
        def.base_game = own.contains(&def.key);
    }
    resources
}
