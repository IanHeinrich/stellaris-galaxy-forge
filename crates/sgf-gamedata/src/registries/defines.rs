//! `common/defines`: the `NGraphics` constants the map uses to draw territory
//! borders, their names and moons, `NCamera`'s spread of a system's space, and the `NGameplay`
//! ones that set how many deposits a new body rolls, how far out a system's inner and outer
//! radii lie and what the setup screen's sliders run between.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sgf_core::cst::Node;
use sgf_core::ops::SystemRadii;
use ts_rs::TS;

use crate::install::script::{ParsedDir, whole};
use crate::registries::species_classes::LeaderAges;

/// Vanilla's `NCamera.SYSTEM_SPACE_SCALE_MULT`: game world units per save unit.
pub(crate) const VANILLA_SPACE_SCALE_MULT: f64 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "BorderDefines")]
pub struct GraphicsDefines {
    pub system_radius: f64,
    pub hyperlane_thickness: f64,
    /// `NGraphics.BORDER_INFLUENCE_MAX_DISTANCE_FACTOR`: how far an owned system or lane
    /// reaches, in multiples of its radius or thickness.
    pub influence_max_distance_factor: f64,
    /// `NGraphics.BORDER_OWNERLESS_SYSTEM_RADIUS`: an unowned system's radius.
    pub ownerless_system_radius: f64,
    /// `NGraphics.BORDER_OWNERLESS_HYPERLANE_THICKNESS`: the thickness of a lane between two
    /// unowned systems.
    pub ownerless_hyperlane_thickness: f64,
    /// `NGraphics.BORDER_OWNERLESS_INFLUENCE_MAX_DISTANCE_FACTOR`: how far an unowned system or
    /// lane reaches.
    pub ownerless_influence_max_distance_factor: f64,
    /// `NGraphics.MOON_SCALE`: how much smaller the map draws a moon than a planet of the same
    /// `planet_size`.
    pub moon_scale: f64,
    /// `NGraphics.MAPNAME_BORDER_MIN_SIZE`: the narrowest an empire's name is written on the
    /// map, in world units, however small its territory.
    pub name_min_width: f64,
    /// How large bodies and models are drawn against their orbits, next to vanilla: vanilla's
    /// `NCamera.SYSTEM_SPACE_SCALE_MULT` over the install's. The game spreads save
    /// coordinates by that define but draws each model at its own size.
    pub body_scale: f64,
}

impl Default for GraphicsDefines {
    fn default() -> Self {
        Self {
            system_radius: 35.0,
            hyperlane_thickness: 20.0,
            influence_max_distance_factor: 1.88,
            ownerless_system_radius: 30.0,
            ownerless_hyperlane_thickness: 20.0,
            ownerless_influence_max_distance_factor: 1.88,
            moon_scale: 0.7,
            name_min_width: 100.0,
            body_scale: 1.0,
        }
    }
}

impl GraphicsDefines {
    /// Every file under `common/defines` in order, a later value replacing an earlier one.
    pub(crate) fn load(files: &ParsedDir) -> Self {
        let mut out = Self::default();
        let mut space_scale = VANILLA_SPACE_SCALE_MULT;
        for (root, src) in files.roots() {
            for camera in root.find_all("NCamera", src) {
                if let Some(mult) =
                    field(camera, "SYSTEM_SPACE_SCALE_MULT", src).filter(|m| *m > 0.0)
                {
                    space_scale = mult;
                }
            }
            for graphics in root.find_all("NGraphics", src) {
                for (target, key) in [
                    (&mut out.system_radius, "BORDER_SYSTEM_RADIUS"),
                    (&mut out.hyperlane_thickness, "BORDER_HYPERLANE_THICKNESS"),
                    (
                        &mut out.influence_max_distance_factor,
                        "BORDER_INFLUENCE_MAX_DISTANCE_FACTOR",
                    ),
                    (
                        &mut out.ownerless_system_radius,
                        "BORDER_OWNERLESS_SYSTEM_RADIUS",
                    ),
                    (
                        &mut out.ownerless_hyperlane_thickness,
                        "BORDER_OWNERLESS_HYPERLANE_THICKNESS",
                    ),
                    (
                        &mut out.ownerless_influence_max_distance_factor,
                        "BORDER_OWNERLESS_INFLUENCE_MAX_DISTANCE_FACTOR",
                    ),
                    (&mut out.moon_scale, "MOON_SCALE"),
                ] {
                    if let Some(n) = field(graphics, key, src) {
                        *target = n;
                    }
                }
                if let Some(width) =
                    field(graphics, "MAPNAME_BORDER_MIN_SIZE", src).filter(|w| *w > 0.0)
                {
                    out.name_min_width = width;
                }
            }
        }
        out.body_scale = VANILLA_SPACE_SCALE_MULT / space_scale;
        out
    }
}

/// `NGameplay`'s `SYSTEM_MIN_INNER_RADIUS`, `SYSTEM_INNER_RADIUS_OFFSET` and
/// `SYSTEM_OUTER_RADIUS_OFFSET`, a later value replacing an earlier one and vanilla's
/// standing for any no file gives.
pub(crate) fn system_radii(files: &ParsedDir) -> SystemRadii {
    let mut out = SystemRadii::VANILLA;
    for (root, src) in files.roots() {
        for gameplay in root.find_all("NGameplay", src) {
            for (target, key) in [
                (&mut out.min_inner, "SYSTEM_MIN_INNER_RADIUS"),
                (&mut out.inner_offset, "SYSTEM_INNER_RADIUS_OFFSET"),
                (&mut out.outer_offset, "SYSTEM_OUTER_RADIUS_OFFSET"),
            ] {
                if let Some(n) = field(gameplay, key, src) {
                    *target = n;
                }
            }
        }
    }
    out
}

/// The lowest and highest value the game's setup screen offers for a setting.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingRange {
    pub min: f64,
    pub max: f64,
}

/// Each setting of a save's `galaxy` block with a slider, and what its `NGameplay` defines
/// start with.
const RANGED_SETTINGS: [(&str, &str); 23] = [
    ("mid_game_start", "MID_GAME_START"),
    ("end_game_start", "END_GAME_START"),
    ("victory_year", "VICTORY_YEAR"),
    (
        "cosmic_storm_early_game_spawn_chance_scale",
        "COSMIC_STORM_SPAWN_CHANCE_SCALE",
    ),
    (
        "cosmic_storm_mid_game_spawn_chance_scale",
        "COSMIC_STORM_SPAWN_CHANCE_SCALE",
    ),
    (
        "cosmic_storm_late_game_spawn_chance_scale",
        "COSMIC_STORM_SPAWN_CHANCE_SCALE",
    ),
    (
        "cosmic_storm_early_game_spawn_max_cap",
        "COSMIC_STORM_SPAWN_MAX_CAP",
    ),
    (
        "cosmic_storm_mid_game_spawn_max_cap",
        "COSMIC_STORM_SPAWN_MAX_CAP",
    ),
    (
        "cosmic_storm_late_game_spawn_max_cap",
        "COSMIC_STORM_SPAWN_MAX_CAP",
    ),
    (
        "cosmic_storm_spawn_cooldown_scale",
        "COSMIC_STORM_SPAWN_COOLDOWN_SCALE",
    ),
    ("cosmic_storm_devastation", "COSMIC_STORM_DEVASTATION"),
    ("voidworms_scaling", "VOIDWORMS_SCALING"),
    ("cutholoids_scaling", "CUTHOLOIDS_SCALING"),
    (
        "fallen_empire_strength_scale",
        "FALLEN_EMPIRE_STRENGTH_SCALE",
    ),
    ("technology", "TECH_COST"),
    ("traditions", "TRADITION_COST"),
    ("naval_capacity_mult", "NAVAL_CAPACITY_MULT"),
    ("command_limit_galaxy_mult", "COMMAND_LIMIT_MULT"),
    ("logistic_ceiling_v2", "LOGISTIC_CEILING"),
    ("growth_scale", "GROWTH_SCALE"),
    ("logistics_fleet_upkeep_costs", "LOGISTICS_FLEET_UPKEEP"),
    ("logistics_planet_deficit_costs", "LOGISTICS_PLANET_DEFICIT"),
    ("ideology_reach_scaling", "IDEOLOGIES_SCALING"),
];

/// Each setting's range by the key a save writes it under, from `NGameplay`'s `*_MIN` and
/// `*_MAX`, a later value replacing an earlier one. One whose range no file gives has none.
pub(crate) fn setting_ranges(files: &ParsedDir) -> BTreeMap<String, SettingRange> {
    let last = |key: &str| {
        files
            .roots()
            .flat_map(|(root, src)| {
                root.find_all("NGameplay", src)
                    .filter_map(move |gameplay| field(gameplay, key, src))
            })
            .last()
    };
    RANGED_SETTINGS
        .iter()
        .filter_map(|(setting, prefix)| {
            let min = last(&format!("{prefix}_MIN"))?;
            let max = last(&format!("{prefix}_MAX"))?;
            Some(((*setting).to_owned(), SettingRange { min, max }))
        })
        .collect()
}

/// Vanilla's `NGameplay.ETHOS_MAX_POINTS`.
pub const VANILLA_ETHIC_POINTS: u32 = 3;

/// `NGameplay.ETHOS_MAX_POINTS`: the points an empire's ethics take together.
pub(crate) fn ethic_points(files: &ParsedDir) -> u32 {
    gameplay(files, "ETHOS_MAX_POINTS").map_or(VANILLA_ETHIC_POINTS, |points| points as u32)
}

/// `NGameplay.LEADER_AGE_MIN` and `LEADER_AGE_MAX`: how old a new leader is whose species sets no
/// ages.
pub(crate) fn leader_ages(files: &ParsedDir) -> LeaderAges {
    let age = |key, vanilla| gameplay(files, key).map_or(vanilla, whole);
    LeaderAges {
        min: age("LEADER_AGE_MIN", 25),
        max: age("LEADER_AGE_MAX", 45),
    }
}

/// The last value the files give `NGameplay.<key>`.
fn gameplay(files: &ParsedDir, key: &str) -> Option<f64> {
    let read = |(root, src): (&Node, &[u8])| {
        let values = root
            .find_all("NGameplay", src)
            .filter_map(|gameplay| field(gameplay, key, src));
        values.last()
    };
    files.roots().filter_map(read).last()
}

/// `NGameplay`: how many traits a leader's level offers, and the levels that offer other ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeaderPicks {
    /// Options besides a higher tier of a trait the leader has.
    pub options: usize,
    /// The same without the Galactic Paragons DLC.
    pub options_without_paragons: usize,
    pub destiny_options: usize,
    /// The level that offers the leader's veteran classes.
    pub subclass_level: u32,
    /// The level that offers destiny traits.
    pub destiny_level: u32,
}

impl Default for LeaderPicks {
    fn default() -> Self {
        Self {
            options: 2,
            options_without_paragons: 4,
            destiny_options: 3,
            subclass_level: 4,
            destiny_level: 8,
        }
    }
}

impl LeaderPicks {
    /// Every file under `common/defines` in order, a later value replacing an earlier one.
    pub(crate) fn load(files: &ParsedDir) -> Self {
        let mut out = Self::default();
        for (root, src) in files.roots() {
            for gameplay in root.find_all("NGameplay", src) {
                let count = |key| field(gameplay, key, src).map(floor);
                let level = |key| field(gameplay, key, src).map(|n| n as u32);
                for (target, read) in [
                    (&mut out.options, count("DEFAULT_TRAIT_OPTIONS_ON_LEVEL_UP")),
                    (
                        &mut out.options_without_paragons,
                        count("NON_PARAGON_TRAIT_OPTIONS_ON_LEVEL_UP"),
                    ),
                    (&mut out.destiny_options, count("NUM_DESTINY_TRAIT_OPTIONS")),
                ] {
                    *target = read.unwrap_or(*target);
                }
                for (target, read) in [
                    (
                        &mut out.subclass_level,
                        level("LEADER_SUBCLASS_CHOICE_LEVEL"),
                    ),
                    (&mut out.destiny_level, level("LEADER_DESTINY_CHOICE_LEVEL")),
                ] {
                    *target = read.unwrap_or(*target);
                }
            }
        }
        out
    }
}

fn field(node: &Node, key: &str, src: &[u8]) -> Option<f64> {
    node.find(key, src)?.scalar_str(src)?.parse().ok()
}

/// `NGameplay`: how many deposits a new body rolls, and the Resource Abundance range.
/// Every file under `common/defines` is read in order, a later value replacing an earlier
/// one, since a mod changes a define by writing it again in a file of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepositDefines {
    pub min_blocked: f64,
    pub min_unblocked: f64,
    pub colony: DepositCounts,
    pub non_colony: DepositCounts,
    pub abundance_default: f64,
    pub abundance_max: f64,
}

/// `*_DEPOSITS_FIXED_BASE` and friends for one kind of body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepositCounts {
    pub fixed_base: f64,
    pub random_base: f64,
    pub fixed_from_size: f64,
    pub random_from_size: f64,
}

impl DepositCounts {
    /// How many draws a body of `size` gets.
    pub fn draws(self, size: f64) -> usize {
        floor(
            self.fixed_base
                + self.random_base
                + (self.fixed_from_size + self.random_from_size) * size,
        )
    }

    /// How many deposits a body of `size` is topped up to.
    pub fn minimum(self, size: f64) -> usize {
        floor(self.fixed_base + self.fixed_from_size * size)
    }
}

fn floor(n: f64) -> usize {
    n.floor().max(0.0) as usize
}

impl Default for DepositDefines {
    fn default() -> Self {
        Self {
            min_blocked: 1.0,
            min_unblocked: 3.0,
            colony: DepositCounts {
                fixed_base: 5.0,
                random_base: 2.0,
                fixed_from_size: 0.2,
                random_from_size: 0.2,
            },
            non_colony: DepositCounts {
                fixed_base: 1.0,
                random_base: 0.0,
                fixed_from_size: 0.0,
                random_from_size: 0.0,
            },
            abundance_default: 2.0,
            abundance_max: 5.0,
        }
    }
}

impl DepositDefines {
    pub(crate) fn load(files: &ParsedDir) -> Self {
        let mut out = Self::default();
        for (root, src) in files.roots() {
            for gameplay in root.find_all("NGameplay", src) {
                out.read(gameplay, src);
            }
        }
        out
    }

    /// The factor a save's `galaxy.resource_abundance` gives, the default when it has none.
    pub fn abundance(&self, saved: Option<f64>) -> f64 {
        saved.unwrap_or(self.abundance_default)
    }

    fn read(&mut self, node: &Node, src: &[u8]) {
        let set = |target: &mut f64, key: &str| {
            if let Some(n) = field(node, key, src) {
                *target = n;
            }
        };
        set(&mut self.min_blocked, "MIN_BLOCKED_DEPOSITS");
        set(&mut self.min_unblocked, "MIN_UNBLOCKED_DEPOSITS");
        for (counts, prefix) in [
            (&mut self.colony, "COLONY"),
            (&mut self.non_colony, "NON_COLONY"),
        ] {
            set(
                &mut counts.fixed_base,
                &format!("{prefix}_DEPOSITS_FIXED_BASE"),
            );
            set(
                &mut counts.random_base,
                &format!("{prefix}_DEPOSITS_RANDOM_BASE"),
            );
            set(
                &mut counts.fixed_from_size,
                &format!("{prefix}_DEPOSITS_FIXED_FROM_SIZE"),
            );
            set(
                &mut counts.random_from_size,
                &format!("{prefix}_DEPOSITS_RANDOM_FROM_SIZE"),
            );
        }
        set(&mut self.abundance_default, "RESOURCE_ABUNDANCE_DEFAULT");
        set(&mut self.abundance_max, "RESOURCE_ABUNDANCE_MAX");
    }
}
