use std::collections::BTreeMap;
use std::sync::Arc;

use sgf_core::ops::SystemRadii;

use crate::registries::galaxy_sizes::GalaxySizes;
use crate::{GalaxyShapes, PrecursorCivilizations, SettingRange};

/// What a galaxy is made with: its shapes, sizes and settings, and the names it draws from.
#[derive(Debug, Clone)]
pub struct Galaxy {
    /// `common/random_names`: every star name a galaxy can be named from, in file order.
    pub star_names: Arc<Vec<String>>,
    /// `common/random_names`: every nebula name a galaxy can be named from, in file order.
    pub nebula_names: Arc<Vec<String>>,
    /// `common/random_names`: every name a galaxy can give a black hole, in file order.
    pub black_hole_names: Arc<Vec<String>>,
    pub galaxy_shapes: Arc<GalaxyShapes>,
    pub galaxy_sizes: Arc<GalaxySizes>,
    /// `NGameplay`'s range for each galaxy setting with a slider, by the key a save writes.
    pub setting_ranges: Arc<BTreeMap<String, SettingRange>>,
    /// `NGameplay`'s rules for how far out a system's inner and outer radii lie.
    pub system_radii: SystemRadii,
    /// `common/precursor_civilizations`: the star flags that mark each precursor's region.
    pub precursors: Arc<PrecursorCivilizations>,
}
