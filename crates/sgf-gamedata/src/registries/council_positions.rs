//! `common/governments/councilors`: the seats of an empire's council.

use std::path::PathBuf;
use std::sync::Arc;

use crate::Diagnostic;
use crate::install::layers::Layout;
use crate::install::script::{self, ParsedDir, Variables};
use crate::registries::registry::InOrder;

pub(crate) const DIR: &str = "common/governments/councilors";
pub(crate) const CIVICS_DIR: &str = "common/governments/civics";

pub type CouncilPositions = InOrder<CouncilPositionDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CouncilPositionDef {
    pub key: String,
    /// The civic that brings the seat, whose icon the game gives it.
    pub civic: Option<String>,
    /// The civic's own `icon`, a texture path or a `GFX_` sprite; `None` for a civic drawn
    /// from the file named after it.
    pub civic_icon: Option<String>,
    /// The seat's own `icon`, for a seat with no civic.
    pub icon: Option<String>,
    /// The definition file it was read from.
    pub source: PathBuf,
}

pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> CouncilPositions {
    let civics = script::parse_dir(layout, CIVICS_DIR, globals, diagnostics);
    ParsedDir::load(layout, DIR, diagnostics)
        .into_defs_in_order(globals, diagnostics)
        .into_iter()
        .map(|(key, def)| {
            let civic = def.scalar("civic");
            let seat = CouncilPositionDef {
                key: key.clone(),
                civic: civic.map(str::to_owned),
                civic_icon: civic
                    .and_then(|civic| civics.get(civic)?.scalar("icon"))
                    .map(str::to_owned),
                icon: def.scalar("icon").map(str::to_owned),
                source: def.file.clone(),
            };
            (key, seat)
        })
        .collect()
}
