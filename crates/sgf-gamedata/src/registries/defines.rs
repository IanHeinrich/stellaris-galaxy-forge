//! `common/defines`: the `NGraphics` constants the map uses to draw territory
//! borders, their names and moons, `NCamera`'s spread of a system's space, and the `NGameplay`
//! ones that set how many deposits a new body rolls, how far out a system's inner and outer
//! radii lie and what the setup screen's sliders run between.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sgf_core::cst::Node;
use sgf_core::emit::OUTPOST_LEVEL;
use sgf_core::format::save::DISCOVERY_DAYS;
use sgf_core::ops::SystemRadii;
use sgf_core::ops::rules::TOP_LEADER_LEVEL;
use ts_rs::TS;

use crate::Diagnostic;
use crate::install::script::{ParsedDir, whole};
use crate::registries::species_classes::LeaderAges;

/// Vanilla's `NCamera.SYSTEM_SPACE_SCALE_MULT`: game world units per save unit.
pub const VANILLA_SPACE_SCALE_MULT: f64 = 10.0;

const CAMERA: &str = "NCamera";
const GRAPHICS: &str = "NGraphics";
const GAMEPLAY: &str = "NGameplay";

/// The defines of every file under `common/defines`, a later value replacing an earlier one,
/// since a mod changes a define by writing it again in a file of its own; and the ones read that no file gives or that hold no value of their kind.
pub(crate) struct Defines<'a> {
    files: &'a ParsedDir,
    missing: RefCell<BTreeSet<String>>,
}

impl<'a> Defines<'a> {
    pub(crate) fn new(files: &'a ParsedDir) -> Self {
        Self {
            files,
            missing: RefCell::default(),
        }
    }

    /// The defines read so far that fell back to vanilla's value, when some did.
    pub(crate) fn report(self) -> Option<Diagnostic> {
        let keys = self.missing.into_inner();
        (!keys.is_empty()).then(|| Diagnostic::DefinesMissing {
            keys: keys.into_iter().collect(),
        })
    }

    /// The last value `read` takes from `<group>.<key>`.
    fn last<T>(
        &self,
        group: &str,
        key: &str,
        read: impl Fn(&Node, &[u8]) -> Option<T>,
    ) -> Option<T> {
        let mut found = None;
        for (root, src) in self.files.roots() {
            for block in root.find_all(group, src) {
                let value = block.find(key, src).and_then(|node| read(node, src));
                found = value.or(found);
            }
        }
        found
    }

    /// `<group>.<key>` as `read` takes it, else `vanilla`, which is reported.
    fn or<T>(
        &self,
        group: &str,
        key: &str,
        vanilla: T,
        read: impl Fn(&Node, &[u8]) -> Option<T>,
    ) -> T {
        self.last(group, key, read).unwrap_or_else(|| {
            self.missing.borrow_mut().insert(format!("{group}.{key}"));
            vanilla
        })
    }

    fn number(&self, group: &str, key: &str, vanilla: f64) -> f64 {
        self.or(group, key, vanilla, number)
    }

    fn above_zero(&self, group: &str, key: &str, vanilla: f64) -> f64 {
        self.or(group, key, vanilla, |node, src| {
            number(node, src).filter(|n| *n > 0.0)
        })
    }

    fn count(&self, key: &str, vanilla: usize) -> usize {
        self.or(GAMEPLAY, key, vanilla, |node, src| {
            number(node, src).map(floor)
        })
    }

    fn whole(&self, key: &str, vanilla: u32) -> u32 {
        self.or(GAMEPLAY, key, vanilla, |node, src| {
            number(node, src).map(whole)
        })
    }
}

fn number(node: &Node, src: &[u8]) -> Option<f64> {
    node.scalar_str(src)?.parse().ok()
}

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
    pub(crate) fn load(defines: &Defines<'_>) -> Self {
        let vanilla = Self::default();
        let graphics = |key, vanilla| defines.number(GRAPHICS, key, vanilla);
        let space_scale =
            defines.above_zero(CAMERA, "SYSTEM_SPACE_SCALE_MULT", VANILLA_SPACE_SCALE_MULT);
        Self {
            system_radius: graphics("BORDER_SYSTEM_RADIUS", vanilla.system_radius),
            hyperlane_thickness: graphics(
                "BORDER_HYPERLANE_THICKNESS",
                vanilla.hyperlane_thickness,
            ),
            influence_max_distance_factor: graphics(
                "BORDER_INFLUENCE_MAX_DISTANCE_FACTOR",
                vanilla.influence_max_distance_factor,
            ),
            ownerless_system_radius: graphics(
                "BORDER_OWNERLESS_SYSTEM_RADIUS",
                vanilla.ownerless_system_radius,
            ),
            ownerless_hyperlane_thickness: graphics(
                "BORDER_OWNERLESS_HYPERLANE_THICKNESS",
                vanilla.ownerless_hyperlane_thickness,
            ),
            ownerless_influence_max_distance_factor: graphics(
                "BORDER_OWNERLESS_INFLUENCE_MAX_DISTANCE_FACTOR",
                vanilla.ownerless_influence_max_distance_factor,
            ),
            moon_scale: graphics("MOON_SCALE", vanilla.moon_scale),
            name_min_width: defines.above_zero(
                GRAPHICS,
                "MAPNAME_BORDER_MIN_SIZE",
                vanilla.name_min_width,
            ),
            body_scale: VANILLA_SPACE_SCALE_MULT / space_scale,
        }
    }
}

/// `NGameplay`'s `SYSTEM_MIN_INNER_RADIUS`, `SYSTEM_INNER_RADIUS_OFFSET` and
/// `SYSTEM_OUTER_RADIUS_OFFSET`.
pub(crate) fn system_radii(defines: &Defines<'_>) -> SystemRadii {
    let vanilla = SystemRadii::VANILLA;
    let radius = |key, vanilla| defines.number(GAMEPLAY, key, vanilla);
    SystemRadii {
        min_inner: radius("SYSTEM_MIN_INNER_RADIUS", vanilla.min_inner),
        inner_offset: radius("SYSTEM_INNER_RADIUS_OFFSET", vanilla.inner_offset),
        outer_offset: radius("SYSTEM_OUTER_RADIUS_OFFSET", vanilla.outer_offset),
    }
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
/// `*_MAX`. One whose range no file gives has none, as in a version that has no such setting.
pub(crate) fn setting_ranges(defines: &Defines<'_>) -> BTreeMap<String, SettingRange> {
    let bound =
        |prefix: &str, end: &str| defines.last(GAMEPLAY, &format!("{prefix}_{end}"), number);
    RANGED_SETTINGS
        .iter()
        .filter_map(|(setting, prefix)| {
            let min = bound(prefix, "MIN")?;
            let max = bound(prefix, "MAX")?;
            Some(((*setting).to_owned(), SettingRange { min, max }))
        })
        .collect()
}

/// Vanilla's `NGameplay.ETHOS_MAX_POINTS`.
pub const VANILLA_ETHIC_POINTS: u32 = 3;

/// `NGameplay.ETHOS_MAX_POINTS`: the points an empire's ethics take together.
pub(crate) fn ethic_points(defines: &Defines<'_>) -> u32 {
    defines.whole("ETHOS_MAX_POINTS", VANILLA_ETHIC_POINTS)
}

/// `NGameplay`: how the game deals an empire its research options.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TechnologyDeal {
    /// `NUM_TECH_ALTERNATIVES`: how many options each area has before anything adds to them.
    pub options: u32,
    /// `TECH_WEIGHT_PREVIOUS_OPTION`: what the weight of one of the last options is times.
    pub previous: f64,
}

/// Vanilla's where no file gives one.
pub(crate) fn technology_deal(defines: &Defines<'_>) -> TechnologyDeal {
    let gameplay = |key| defines.last(GAMEPLAY, key, number);
    TechnologyDeal {
        options: gameplay("NUM_TECH_ALTERNATIVES").map_or(3, whole),
        previous: gameplay("TECH_WEIGHT_PREVIOUS_OPTION").unwrap_or(0.5),
    }
}

/// `NGameplay.LEADER_AGE_MIN` and `LEADER_AGE_MAX`: how old a new leader is whose species sets no
/// ages.
pub(crate) fn leader_ages(defines: &Defines<'_>) -> LeaderAges {
    LeaderAges {
        min: defines.whole("LEADER_AGE_MIN", 25),
        max: defines.whole("LEADER_AGE_MAX", 45),
    }
}

/// `NGameplay`: how long a truce lasts, and where the game's words for relations begin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiplomacyDefines {
    pub truce_years: u32,
    /// Relations this high or higher.
    pub excellent: f64,
    pub good: f64,
    /// Relations this low or lower.
    pub poor: f64,
    pub terrible: f64,
}

impl DiplomacyDefines {
    pub const VANILLA: Self = Self {
        truce_years: 10,
        excellent: 750.0,
        good: 300.0,
        poor: -300.0,
        terrible: -750.0,
    };

    pub(crate) fn load(defines: &Defines<'_>) -> Self {
        let opinion = |key, vanilla| defines.or(GAMEPLAY, key, vanilla, number);
        Self {
            truce_years: defines.whole("TRUCE_YEARS", Self::VANILLA.truce_years),
            excellent: opinion("OPINION_EXCELLENT", Self::VANILLA.excellent),
            good: opinion("OPINION_GOOD", Self::VANILLA.good),
            poor: opinion("OPINION_POOR", Self::VANILLA.poor),
            terrible: opinion("OPINION_TERRIBLE", Self::VANILLA.terrible),
        }
    }
}

/// `NGameplay.ARCHAEOLOGICAL_SITE_DISCOVERY_DAYS`: the days a dig site nobody has touched holds.
pub(crate) fn dig_site_days(defines: &Defines<'_>) -> u32 {
    defines.whole("ARCHAEOLOGICAL_SITE_DISCOVERY_DAYS", DISCOVERY_DAYS)
}

/// `NGameplay.STARBASE_BASE_LEVEL`: the level an empire's new starbase starts at.
pub(crate) fn starbase_base_level(defines: &Defines<'_>) -> String {
    defines.or(
        GAMEPLAY,
        "STARBASE_BASE_LEVEL",
        OUTPOST_LEVEL.to_owned(),
        |node, src| node.text(src).map(|text| text.into_owned()),
    )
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
    /// The highest level the game gives a leader, and the last that brings a trait pick.
    pub top_level: u32,
    /// How many of `LEADER_TRAIT_SELECTION_LEVELS` are the first: the traits a leader is hired
    /// with.
    pub first_traits: usize,
}

impl Default for LeaderPicks {
    fn default() -> Self {
        Self {
            options: 2,
            options_without_paragons: 4,
            destiny_options: 3,
            subclass_level: 4,
            destiny_level: 8,
            top_level: TOP_LEADER_LEVEL,
            first_traits: 1,
        }
    }
}

impl LeaderPicks {
    pub(crate) fn load(defines: &Defines<'_>) -> Self {
        let vanilla = Self::default();
        Self {
            options: defines.count("DEFAULT_TRAIT_OPTIONS_ON_LEVEL_UP", vanilla.options),
            options_without_paragons: defines.count(
                "NON_PARAGON_TRAIT_OPTIONS_ON_LEVEL_UP",
                vanilla.options_without_paragons,
            ),
            destiny_options: defines.count("NUM_DESTINY_TRAIT_OPTIONS", vanilla.destiny_options),
            subclass_level: defines.whole("LEADER_SUBCLASS_CHOICE_LEVEL", vanilla.subclass_level),
            destiny_level: defines.whole("LEADER_DESTINY_CHOICE_LEVEL", vanilla.destiny_level),
            top_level: defines.whole("LEADER_MAX_SKILL_CAP", vanilla.top_level),
            first_traits: defines.or(
                GAMEPLAY,
                "LEADER_TRAIT_SELECTION_LEVELS",
                vanilla.first_traits,
                |levels, src| {
                    let first = |level: &&Node| level.scalar_str(src) == Some("1");
                    (levels.scalar_span().is_none())
                        .then(|| levels.children().iter().filter(first).count())
                },
            ),
        }
    }
}

/// `NGameplay`: how many deposits a new body rolls, and the Resource Abundance range.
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
    pub(crate) fn load(defines: &Defines<'_>) -> Self {
        let vanilla = Self::default();
        let gameplay = |key: &str, vanilla| defines.number(GAMEPLAY, key, vanilla);
        let counts = |prefix: &str, vanilla: DepositCounts| {
            let of = |end: &str, vanilla| gameplay(&format!("{prefix}_DEPOSITS_{end}"), vanilla);
            DepositCounts {
                fixed_base: of("FIXED_BASE", vanilla.fixed_base),
                random_base: of("RANDOM_BASE", vanilla.random_base),
                fixed_from_size: of("FIXED_FROM_SIZE", vanilla.fixed_from_size),
                random_from_size: of("RANDOM_FROM_SIZE", vanilla.random_from_size),
            }
        };
        Self {
            min_blocked: gameplay("MIN_BLOCKED_DEPOSITS", vanilla.min_blocked),
            min_unblocked: gameplay("MIN_UNBLOCKED_DEPOSITS", vanilla.min_unblocked),
            colony: counts("COLONY", vanilla.colony),
            non_colony: counts("NON_COLONY", vanilla.non_colony),
            abundance_default: gameplay("RESOURCE_ABUNDANCE_DEFAULT", vanilla.abundance_default),
            abundance_max: gameplay("RESOURCE_ABUNDANCE_MAX", vanilla.abundance_max),
        }
    }

    /// The factor a save's `galaxy.resource_abundance` gives, the default when it has none.
    pub fn abundance(&self, saved: Option<f64>) -> f64 {
        saved.unwrap_or(self.abundance_default)
    }
}
