use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use sgf_core::ops::{RingFlags, RingMarks};

use crate::initializers::placements::InitializerRuin;
use crate::install::script::Def;
use crate::{
    Bypasses, GraphicalCultures, MegastructureTypes, SectionTemplates, ShipSizes, StarbaseLevels,
};

/// What is built in a system: megastructures, bypasses, starbases and ships.
#[derive(Debug, Clone)]
pub struct Structures {
    /// `common/megastructures`: the model and placement of each megastructure type.
    pub megastructures: Arc<MegastructureTypes>,
    /// `common/megastructures` as parsed, which [`crate::GameData::derive`] reads the types from.
    pub(crate) megastructure_defs: Arc<BTreeMap<String, Def>>,
    /// The megastructure types the game's own files define, those a mod's file replaced
    /// included.
    pub(crate) vanilla_megastructures: Arc<BTreeSet<String>>,
    /// The rings each ring world chain lays out, with the flags a delete clears, worked out
    /// once for these registries.
    pub(crate) ring_flags: Arc<OnceLock<Vec<RingFlags>>>,
    /// What those rings leave at any stage, worked out once for these registries.
    pub(crate) ring_marks: Arc<OnceLock<RingMarks>>,
    /// The megastructures the initializers spawn with no owner, worked out the first time they
    /// are asked for.
    pub(crate) ruins: Arc<OnceLock<Vec<InitializerRuin>>>,
    pub bypasses: Arc<Bypasses>,
    pub starbase_levels: Arc<StarbaseLevels>,
    pub ship_sizes: Arc<ShipSizes>,
    /// `common/section_templates`, by each template's `key`.
    pub section_templates: Arc<SectionTemplates>,
    /// `common/graphical_culture`: the culture each culture's models fall back to.
    pub graphical_cultures: Arc<GraphicalCultures>,
}
