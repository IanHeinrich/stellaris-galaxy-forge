//! Which of the install's `misc_system_init` layouts the generator can build once their
//! script is dropped: the plain ones it rolls at random, the special ones a user picks by
//! name, and the rest. The rules read what a layout is made of, so a mod's layouts fall
//! into the same groups as the game's.

use std::collections::{HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use sgf_core::archive;
use sgf_core::message::Message;
use sgf_core::placements::SPAWN_MEGASTRUCTURE;
use sgf_core::session::Session;
use sgf_core::views::Capabilities;
use ts_rs::TS;

use crate::GameData;
use crate::condition::{Condition, Subject};
use crate::game_data::Bodies;
use crate::generate::body_effects::{self, Dropping};
use crate::generate::layout_structures;
use crate::initializers::rolls::list_members;
use crate::initializers::{BodyClass, InitAsteroidBelt, InitPlanet, Initializer};
use crate::install::layers::VANILLA;
use crate::install::script::Range;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::registries::star_classes::{StarClass, StarList};

/// The `usage` of the initializers a galaxy fills its ordinary systems with.
pub const USAGE: &str = "misc_system_init";
/// The star flag of the game's unique systems, which its timeline reads when an empire
/// takes control of one.
pub const UNIQUE_SYSTEM: &str = "unique_system";
/// The trigger that reads a galaxy setting, such as how many primitives the galaxy has.
const GALAXY_SETUP: &str = "check_galaxy_setup_value";

/// A layout the Special menu offers converted to a system no one owns: built without its
/// usage, odds, neighbour systems and system script, its home and colonised planets left
/// uncolonised, and what its bodies' script does to an empire, a colony or a pre-FTL
/// civilisation dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Converted {
    /// The initializer's key.
    pub key: &'static str,
    /// Listed with the unique systems, though the game does not flag it [`UNIQUE_SYSTEM`].
    pub unique: bool,
    /// A localisation key the menu shows in place of the label it builds, for a layout
    /// with no fixed name.
    pub label: Option<&'static str>,
    /// Star flags the game's events read as the dropped guardians or fleets being there.
    pub drops: &'static [&'static str],
}

impl Converted {
    /// A layout the menu lists with the other special systems, keeping no flag of its own.
    const fn special(key: &'static str) -> Self {
        Self {
            key,
            unique: false,
            label: None,
            drops: &[],
        }
    }

    /// A layout the menu lists with the unique systems, keeping no flag of its own.
    const fn unique(key: &'static str) -> Self {
        Self {
            unique: true,
            ..Self::special(key)
        }
    }

    /// The system keeps `flag`: events find the systems they placed by flag.
    pub fn keeps(&self, flag: &str) -> bool {
        !EMPIRE_START_FLAGS.contains(&flag) && !self.drops.contains(&flag)
    }
}

/// The game's start-system star flags (`has_special_star_flag_trigger`), which a system no
/// empire starts in does not carry: origins look for them near a capital.
pub const EMPIRE_START_FLAGS: [&str; 6] = [
    "empire_home_system",
    "empire_cluster",
    "neighbor_t1",
    "neighbor_t2",
    "neighbor_t1_first_colony",
    "neighbor_t2_second_colony",
];

/// The layouts the generator builds by converting them.
pub const CONVERTED_LAYOUTS: [Converted; 19] = [
    Converted {
        key: "sol_system_initializer",
        unique: true,
        label: None,
        drops: &[],
    },
    Converted::special("new_bratulla_initializer"),
    Converted {
        label: Some("NAME_Zanaam"),
        // Entering the system hails the guardians, which a copy comes without.
        drops: &["guardians_of_zanaam"],
        ..Converted::special("special_init_06")
    },
    Converted::special("great_wound_system"),
    Converted::special("breachsealer_system"),
    Converted::special("vultaumar_system"),
    Converted::special("fen_habbanis_system"),
    Converted::special("irass_system"),
    Converted::special("last_baol_system"),
    Converted::special("sol_neighbor_t1"),
    Converted::unique("sol_neighbor_t1_no_guaranteed_colony"),
    Converted::unique("sol_neighbor_t2"),
    Converted::unique("sol_neighbor_t2_no_guaranteed_colony"),
    Converted::special("hostile_init_16"),
    Converted::special("hostile_init_21"),
    Converted::special("holibrae_initializer"),
    Converted::special("the_chosen_escapee_initializer"),
    Converted::special("cybrex_system"),
    Converted::special("unique_system_initializer_01"),
];

/// Systems the game places together, which the Special menu adds as one: a home layout and
/// the members its chain of `neighbor_system` and `spawn_system` places, with the lanes the
/// game lays between them. How far each member lands is read from that chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cluster {
    pub key: &'static str,
    /// The message key of what the menu calls it: `Junk Ratlings`.
    pub label: &'static str,
    /// The message key of what adding it says: `Added the Junk Ratlings: 3 systems and 2 lanes`.
    pub added: &'static str,
    /// The message key of the note that its event chain stays with the systems already there.
    pub story_kept: &'static str,
    pub home: &'static str,
    /// The message key of what the menu calls the home offered alone, in place of the label it
    /// builds; `None` keeps that label.
    pub home_label: Option<&'static str>,
    /// The other layouts, each placed after the one its lane leads from.
    pub members: &'static [&'static str],
    pub lanes: ClusterLanes,
}

/// Which members of a [`Cluster`] a lane joins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterLanes {
    /// One lane from the home to each member.
    Star,
    /// One lane per pair, the first of each spawning the second.
    Pairs(&'static [(&'static str, &'static str)]),
}

/// The systems of a [`Cluster`] an add writes into one document, and the lanes between them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClusterPlan {
    /// The home first.
    pub layouts: Vec<&'static str>,
    /// Each lane as the indices into `layouts` of the system it leads from and the one it
    /// leads to.
    pub links: Vec<(usize, usize)>,
}

/// Whether a system goes into `session`'s document as a statement naming its initializer,
/// which the game runs itself when it makes the galaxy, `spawn_system` among it.
pub fn runs_scripts(session: &Session) -> bool {
    Capabilities::of(session.doc()).create_systems
}

impl Cluster {
    /// What an add writes of it: every layout, but in a document whose systems run their own
    /// script, one that the system its lane leads from creates with `spawn_system`, which the
    /// game makes there itself, and the lanes to it.
    pub fn plan(&self, gd: &GameData, runs_scripts: bool) -> ClusterPlan {
        let created = |from: &str, to: &str| {
            runs_scripts
                && gd
                    .initializers
                    .get(from)
                    .is_some_and(|init| init.creates.iter().any(|created| created == to))
        };
        let links = self.links();
        let mut layouts = vec![self.home];
        for &member in self.members {
            let led = links
                .iter()
                .any(|&(from, to)| to == member && layouts.contains(&from) && !created(from, to));
            if led {
                layouts.push(member);
            }
        }
        let index = |layout: &str| layouts.iter().position(|held| *held == layout);
        let links = links
            .iter()
            .filter_map(|&(from, to)| Some((index(from)?, index(to)?)))
            .collect();
        ClusterPlan { layouts, links }
    }

    /// Its layouts, the home first.
    pub fn layouts(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.home).chain(self.members.iter().copied())
    }

    /// Each lane as the layout it leads from and the one it leads to, which that one's
    /// chain places.
    pub fn links(&self) -> Vec<(&'static str, &'static str)> {
        match self.lanes {
            ClusterLanes::Star => self
                .members
                .iter()
                .map(|&member| (self.home, member))
                .collect(),
            ClusterLanes::Pairs(pairs) => pairs.to_vec(),
        }
    }
}

const SOL_LANES: [(&str, &str); 4] = [
    ("sol_system_initializer", "sol_neighbor_t1"),
    (
        "sol_system_initializer",
        "sol_neighbor_t1_no_guaranteed_colony",
    ),
    ("sol_neighbor_t1", "sol_neighbor_t2_no_guaranteed_colony"),
    ("sol_neighbor_t1_no_guaranteed_colony", "sol_neighbor_t2"),
];

/// The clusters the Special menu offers.
pub const CLUSTERS: [Cluster; 3] = [
    Cluster {
        key: "junk_ratlings",
        label: "core.cluster.junk_ratlings.label",
        added: "core.cluster.junk_ratlings.added",
        story_kept: "core.cluster.junk_ratlings.story_kept",
        home: "ratling_1_1",
        home_label: Some("core.cluster.junk_ratlings.home_label"),
        members: &["ratling_1_2", "ratling_1_3"],
        // distar.295 joins the home to each partner when the game starts.
        lanes: ClusterLanes::Star,
    },
    Cluster {
        key: "legendary_leader",
        label: "core.cluster.legendary_leader.label",
        added: "core.cluster.legendary_leader.added",
        story_kept: "core.cluster.legendary_leader.story_kept",
        home: "legendary_leader_start_site",
        // Its fixed name, Dugar, tells a player nothing of the Legendary Leader.
        home_label: Some("core.cluster.legendary_leader.home_label"),
        members: &[
            "legendary_leader_1st_site",
            "legendary_leader_2nd_site",
            "legendary_leader_3rd_site",
        ],
        lanes: ClusterLanes::Star,
    },
    Cluster {
        key: "sol_neighbours",
        label: "core.cluster.sol_neighbours.label",
        added: "core.cluster.sol_neighbours.added",
        story_kept: "core.cluster.sol_neighbours.story_kept",
        home: "sol_system_initializer",
        home_label: None,
        members: &[
            "sol_neighbor_t1",
            "sol_neighbor_t1_no_guaranteed_colony",
            "sol_neighbor_t2",
            "sol_neighbor_t2_no_guaranteed_colony",
        ],
        lanes: ClusterLanes::Pairs(&SOL_LANES),
    },
];

/// What a cluster layout's own `init_effect` runs to place the other systems, which the
/// cluster's add places itself.
const CLUSTER_PLACED: [&str; 2] = ["spawn_system", "reroll_random"];

/// The entry of [`CLUSTERS`] keyed `key`.
pub fn cluster(key: &str) -> Option<&'static Cluster> {
    CLUSTERS.iter().find(|cluster| cluster.key == key)
}

/// `init` is the home of a cluster.
pub fn cluster_home(init: &Initializer) -> bool {
    CLUSTERS.iter().any(|cluster| cluster.home == init.name)
}

/// The layout is a member of a cluster, and not its home.
pub fn cluster_member(init: &Initializer) -> bool {
    CLUSTERS
        .iter()
        .any(|cluster| cluster.members.contains(&init.name.as_str()))
}

/// The entry of [`CONVERTED_LAYOUTS`] for `init`, when it has one.
pub fn converted(init: &Initializer) -> Option<&'static Converted> {
    CONVERTED_LAYOUTS
        .iter()
        .find(|layout| layout.key == init.name)
}

/// The star flags a system built from `init` has.
pub(crate) fn star_flags(init: &Initializer) -> Vec<String> {
    let kept = |flag: &&String| converted(init).is_none_or(|layout| layout.keeps(flag));
    init.flags.iter().filter(kept).cloned().collect()
}

/// The name of the mod that defines `init`; none for the game's own.
pub fn defining_mod<'g>(gd: &'g GameData, init: &Initializer) -> Option<&'g str> {
    gd.layout
        .layer_of(&init.source)
        .map(|(layer, _)| layer.name.as_str())
        .filter(|name| *name != VANILLA)
}

/// A mod's layout with no `usage`, which no galaxy places: an event or another layout spawns
/// it. The Special menu offers it by name, unless a star-class pick of its own class draws
/// it; a random add never gives it. A key the game's own files define is a story system,
/// offered only as one of [`CONVERTED_LAYOUTS`], even when a mod's copy of it won.
pub fn unplaced(gd: &GameData, init: &Initializer) -> bool {
    init.usage.is_none()
        && converted(init).is_none()
        && !gd.initializers.defined_by_the_game(&init.name)
}

/// What the generator makes of a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Eligibility {
    /// One star from a list, ordinary bodies and belts, no script: rolled at random.
    Plain,
    /// Built from its star, bodies and belts, with their deposit and modifier effects, and
    /// its other script dropped: picked by name.
    Special,
    Unsupported(Unsupported),
}

/// Why the generator cannot build a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unsupported {
    /// Its `usage` is not [`USAGE`].
    Usage,
    /// Its odds are 0 or absent, so only an event places it.
    EventOnly,
    /// Its `class` names no star class or list.
    NoStar,
    /// A class it can give has several stars, and its star blocks, `class = star` or a star's
    /// class, are not as many. A class of one star takes any number: the Great Wound's extra
    /// black holes.
    StarCount {
        blocks: usize,
        stars: usize,
    },
    /// A body numbers what orbits it by this `satellite_naming_policy`, which the add does
    /// not write.
    Naming(String),
    /// Its star is written as this planet class, which none of its star classes has.
    StarMismatch(String),
    /// Flagged `guardian`: events find it to spawn or wake its guardian.
    Guardian,
    /// It places other systems beside it.
    Linked,
    /// It spawns a megastructure the add cannot write as its script places it.
    Megastructure,
    Bypass,
    Starbase,
    /// A body is a colony or an empire's home.
    Colonised,
    PreFtl,
    /// A belt without a type or radius.
    Belt,
    /// A body's class, as written, is none the generator can draw.
    Body(String),
    /// A moon has moons, or an asteroid has.
    Moons,
    /// An effect it can neither write nor drop, by its key.
    Effect(String),
}

impl Unsupported {
    /// The reason as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::Usage => Message::new("errors.layout.usage").arg("usage", USAGE),
            Self::EventOnly => Message::new("errors.layout.event_only"),
            Self::NoStar => Message::new("errors.layout.no_star"),
            Self::StarCount { blocks, stars } => Message::new("errors.layout.star_count")
                .count(*blocks)
                .arg("stars", stars.to_string()),
            Self::Naming(policy) => Message::new("errors.layout.naming").arg("policy", policy),
            Self::StarMismatch(class) => {
                Message::new("errors.layout.star_mismatch").arg("class", class)
            }
            Self::Guardian => Message::new("errors.layout.guardian"),
            Self::Linked => Message::new("errors.layout.linked"),
            Self::Megastructure => Message::new("errors.layout.megastructure"),
            Self::Bypass => Message::new("errors.layout.bypass"),
            Self::Starbase => Message::new("errors.layout.starbase"),
            Self::Colonised => Message::new("errors.layout.colonised"),
            Self::PreFtl => Message::new("errors.layout.pre_ftl"),
            Self::Belt => Message::new("errors.layout.belt"),
            Self::Body(class) => Message::new("errors.layout.body").arg("class", class),
            Self::Moons => Message::new("errors.layout.moons"),
            Self::Effect(key) => Message::new("errors.layout.effect").arg("effect", key),
        }
    }
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message().fmt(f)
    }
}

/// What the generator makes of `init`.
pub fn eligibility(gd: &GameData, init: &Initializer) -> Eligibility {
    match gd.eligibility().get(&init.name) {
        Some(known) => known.clone(),
        None => judge(gd, init),
    }
}

/// The layouts [`crate::generate::generate`] rolls at random.
pub fn plain_initializers(gd: &GameData) -> Vec<&Initializer> {
    gd.initializers
        .iter()
        .filter(|i| eligibility(gd, i) == Eligibility::Plain)
        .collect()
}

pub(crate) fn judge(gd: &GameData, init: &Initializer) -> Eligibility {
    if plain(gd, init) {
        return Eligibility::Plain;
    }
    match unsupported(gd, init) {
        Some(why) => Eligibility::Unsupported(why),
        None => Eligibility::Special,
    }
}

/// The layouts a user picks by name, in the install's key order.
pub fn special_initializers(gd: &GameData) -> Vec<&Initializer> {
    gd.initializers
        .iter()
        .filter(|i| eligibility(gd, i) == Eligibility::Special)
        .collect()
}

/// What the Special menu knows of a save: the DLC it was played with and how many systems
/// of its galaxy each layout made.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaveFacts {
    /// The save's `required_dlcs`.
    pub dlcs: HashSet<String>,
    /// Systems by their `initializer`.
    pub layouts: HashMap<String, u32>,
}

impl SaveFacts {
    pub fn read(session: &Session) -> Self {
        let dlcs = archive::parse_meta(session.doc().meta())
            .map(|meta| meta.required_dlcs.into_iter().collect())
            .unwrap_or_default();
        let mut layouts: HashMap<String, u32> = HashMap::new();
        for system in session.graph().systems.values() {
            *layouts.entry(system.initializer.clone()).or_default() += 1;
        }
        Self { dlcs, layouts }
    }

    /// How many systems of the galaxy record `layout` as their initializer.
    pub fn in_galaxy(&self, layout: &str) -> u32 {
        self.layouts.get(layout).copied().unwrap_or(0)
    }

    /// The DLC `init`'s odds need, and whether this save has it.
    pub fn dlc_need(&self, gd: &GameData, init: &Initializer) -> Option<DlcNeed> {
        required_dlc(gd, init).map(|name| DlcNeed {
            met: self.has_dlc(&name),
            name,
        })
    }

    /// The save's `required_dlcs` lists `dlc`.
    pub fn has_dlc(&self, dlc: &str) -> bool {
        self.dlcs.contains(dlc)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DlcNeed {
    /// As `host_has_dlc` and the save's `required_dlcs` name it.
    pub name: String,
    /// The save's `required_dlcs` lists it.
    pub met: bool,
}

/// A condition judged by the DLC alone, as a layout's odds and a body's `if`s are.
pub(crate) struct Dlc<'a> {
    has: Box<dyn Fn(&str) -> bool + 'a>,
    triggers: &'a ScriptedTriggers,
}

impl<'a> Dlc<'a> {
    /// The DLC of `save`, or every DLC without one.
    pub(crate) fn of(gd: &'a GameData, save: Option<&'a SaveFacts>) -> Self {
        Self {
            has: Box::new(move |dlc| save.is_none_or(|save| save.has_dlc(dlc))),
            triggers: &gd.scripted_triggers,
        }
    }

    /// The DLC of `save`, and `added` too.
    pub(crate) fn with(gd: &'a GameData, save: &'a SaveFacts, added: &'a str) -> Self {
        Self {
            has: Box::new(move |dlc| dlc == added || save.has_dlc(dlc)),
            triggers: &gd.scripted_triggers,
        }
    }

    /// Every DLC but `missing`.
    fn without(gd: &'a GameData, missing: &'a str) -> Self {
        Self {
            has: Box::new(move |dlc| dlc != missing),
            triggers: &gd.scripted_triggers,
        }
    }
}

impl Subject for Dlc<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        match leaf {
            Condition::HostDlc(dlc) => Some((self.has)(dlc)),
            // The galaxy settings are unknown, and a check of them is taken to pass.
            Condition::Unknown(key) if key == GALAXY_SETUP => Some(true),
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.triggers)
    }
}

/// The weight a galaxy draws `init` with: its `usage_odds`, as a number or as a
/// [`crate::weight::Weight`] block. A DLC check is
/// answered from `save`, and holds without one. Any other condition (a cluster, the
/// galaxy's setup, a neighbour) is taken as unmet, and so is the modifier it is part of.
pub fn odds(gd: &GameData, init: &Initializer, save: Option<&SaveFacts>) -> f64 {
    odds_with(init, &Dlc::of(gd, save))
}

/// A layout with no fixed system name and no `max_instances`: one a star-class pick may
/// give. A named or capped layout is placed only when it is asked for by name.
pub fn generic(init: &Initializer) -> bool {
    init.display_name.is_none() && init.max_instances.is_none()
}

fn odds_with(init: &Initializer, dlc: &Dlc<'_>) -> f64 {
    match (&init.usage_weight, init.usage_odds) {
        (Some(weight), _) => weight.evaluate(dlc),
        (None, odds) => odds.unwrap_or(0.0),
    }
}

/// A layout galaxy generation draws at random for an ordinary system. One that sets flags is
/// ordinary only when it is [`plain`]: Real Space sets `misc_system` on every ordinary layout,
/// and `magnetar` on a special one.
pub fn ordinary(gd: &GameData, init: &Initializer) -> bool {
    drawn_at_random(init) && (init.flags.is_empty() || plain(gd, init))
}

/// A layout with odds of its own, and no effects, countries, cap, neighbour systems or starbase.
fn drawn_at_random(init: &Initializer) -> bool {
    init.usage.as_deref() == Some(USAGE)
        && init.usage_odds.is_some_and(|odds| odds > 0.0)
        && !init.init_effect
        && init.countries.is_empty()
        && init.max_instances.is_none()
        && init.spawns.is_empty()
        && init.starbase.is_none()
}

/// A system [`drawn_at_random`] from a star list, its stars the `class = star` blocks, with
/// no special bodies: one the generator builds. A star may stand off the centre and have
/// planets of its own. Its belts and fixed asteroids are kept.
fn plain(gd: &GameData, init: &Initializer) -> bool {
    let Some(first) = init.planets.first() else {
        return false;
    };
    drawn_at_random(init)
        && init.asteroid_belts.iter().all(belt_measured)
        && star_list(gd, init, star_blocks(init))
        && first.class == BodyClass::Star
        && unnamed_policy(gd, &init.planets).is_none()
        && init.planets.iter().all(|block| match block.class {
            BodyClass::Star => {
                block.count == Range::fixed(1.0)
                    && block.moons.iter().all(|planet| plain_planet(gd, planet))
            }
            _ => plain_planet(gd, block),
        })
}

/// A plain body about the centre or a star, with plain moons.
fn plain_planet(gd: &GameData, planet: &InitPlanet) -> bool {
    plain_body(gd, planet, true)
        && (planet.moons.is_empty() || !asteroid(&gd.bodies, &planet.class))
        && planet
            .moons
            .iter()
            .all(|moon| plain_body(gd, moon, false) && moon.moons.is_empty())
}

/// How many of `init`'s own blocks are written `class = star`.
pub(crate) fn star_blocks(init: &Initializer) -> usize {
    init.planets
        .iter()
        .filter(|p| p.class == BodyClass::Star)
        .count()
}

/// The `satellite_naming_policy` the add writes for what a star holds: its planets in roman
/// numerals, as the game's saves show.
const STAR_NAMING: &str = "upper_case_roman_numerals";
/// The `satellite_naming_policy` the add writes for what a planet holds: its moons in letters.
const PLANET_NAMING: &str = "lower_case_latin_letters";

/// The first `satellite_naming_policy` of `blocks` or what they hold that is not the one the
/// add writes for a body of that kind: [`STAR_NAMING`] on a star, [`PLANET_NAMING`] on any
/// other body.
fn unnamed_policy(gd: &GameData, blocks: &[InitPlanet]) -> Option<String> {
    blocks.iter().find_map(|block| {
        let written = match star_body(&gd.bodies, &block.class) {
            true => STAR_NAMING,
            false => PLANET_NAMING,
        };
        block
            .stated
            .satellite_naming
            .clone()
            .filter(|policy| policy != written)
            .or_else(|| unnamed_policy(gd, &block.moons))
    })
}

pub(crate) fn belt_measured(belt: &InitAsteroidBelt) -> bool {
    !belt.kind.is_empty() && belt.radius.is_some()
}

fn asteroid(bodies: &Bodies, class: &BodyClass) -> bool {
    class
        .named()
        .and_then(|key| bodies.planet_classes.get(key))
        .is_some_and(|c| c.asteroid)
}

/// A star list whose every class has `stars` star bodies, one for each `class = star` block.
fn star_list(gd: &GameData, init: &Initializer, stars: usize) -> bool {
    let StarSource::List(list) = star_source(gd, init) else {
        return false;
    };
    list.stars.iter().all(|key| {
        gd.bodies
            .star_classes
            .get(key)
            .is_some_and(|class| class.planets.len() == stars)
    })
}

/// A random body, or one of a fixed class or a planet list whose classes are no star; an
/// asteroid only when `asteroids` allows it.
fn plain_body(gd: &GameData, body: &InitPlanet, asteroids: bool) -> bool {
    let fits = |class: &PlanetClassDef| !class.star && (asteroids || !class.asteroid);
    let class = match &body.class {
        BodyClass::Random(None) => true,
        BodyClass::Named(key) => match gd.bodies.planet_classes.get(key) {
            Some(class) => fits(class),
            None => list_members(gd, key, !asteroids)
                .is_some_and(|listed| !listed.is_empty() && listed.into_iter().all(fits)),
        },
        _ => false,
    };
    class && !body.colonised && !body.pre_ftl && body.sites.is_empty()
}

/// Whether `class`, as a layout writes it, is a star's planet class.
pub(crate) fn star_body(bodies: &Bodies, class: &BodyClass) -> bool {
    match class {
        BodyClass::Star => true,
        BodyClass::Named(key) => bodies.planet_classes.get(key).is_some_and(|c| c.star),
        BodyClass::Random(_) => false,
    }
}

fn unsupported(gd: &GameData, init: &Initializer) -> Option<Unsupported> {
    let converted = converted(init).is_some();
    let clustered = cluster_home(init) || cluster_member(init);
    let by_name = converted || clustered || unplaced(gd, init);
    if !by_name && init.usage.as_deref() != Some(USAGE) {
        return Some(Unsupported::Usage);
    }
    if !by_name && odds(gd, init, None) <= 0.0 {
        return Some(Unsupported::EventOnly);
    }
    if let Some(why) = star_unsupported(gd, init) {
        return Some(why);
    }
    if let Some(policy) = unnamed_policy(gd, &init.planets) {
        return Some(Unsupported::Naming(policy));
    }
    if init.flags.iter().any(|flag| flag == "guardian") {
        return Some(Unsupported::Guardian);
    }
    if !converted && !clustered && !init.spawns.is_empty() {
        return Some(Unsupported::Linked);
    }
    if let Err(why) = layout_structures(gd, init) {
        return Some(why);
    }
    let bypasses = &init.bypasses;
    if !bypasses.own.is_empty()
        || bypasses.random_wormhole_pairs > 0
        || bypasses.random_gateways > 0
    {
        return Some(Unsupported::Bypass);
    }
    if init.starbase.is_some() {
        return Some(Unsupported::Starbase);
    }
    if !init.asteroid_belts.iter().all(belt_measured) {
        return Some(Unsupported::Belt);
    }
    let dropping = match converted {
        true => Dropping::Converted,
        false => Dropping::Script,
    };
    if let Some(why) = init
        .planets
        .iter()
        .find_map(|planet| body_unsupported(gd, planet, false, dropping))
    {
        return Some(why);
    }
    if let Some(key) = init
        .planets
        .iter()
        .find_map(|planet| unwritten(gd, planet, dropping))
    {
        return Some(Unsupported::Effect(key));
    }
    if converted {
        return None;
    }
    let def = gd.initializers.spliced(&init.name)?;
    def.node
        .find_all("init_effect", &def.src)
        .find_map(|block| {
            let written: &[&str] = match clustered {
                true => &[SPAWN_MEGASTRUCTURE, CLUSTER_PLACED[0], CLUSTER_PLACED[1]],
                false => &[SPAWN_MEGASTRUCTURE],
            };
            body_effects::undropped(block, def, Dropping::Script, written)
        })
        .map(Unsupported::Effect)
}

/// The first effect of `body` or its moons the generator can neither write nor drop, or
/// an `if` it cannot decide from the DLC.
fn unwritten(gd: &GameData, body: &InitPlanet, dropping: Dropping) -> Option<String> {
    body.unwritten
        .get(dropping)
        .clone()
        .or_else(|| body_effects::undecided(&body.effects, &Dlc::of(gd, None)))
        .or_else(|| {
            body.moons
                .iter()
                .find_map(|moon| unwritten(gd, moon, dropping))
        })
}

fn star_unsupported(gd: &GameData, init: &Initializer) -> Option<Unsupported> {
    let stars: Vec<&str> = match star_source(gd, init) {
        StarSource::Fixed(class) => vec![class.key.as_str()],
        StarSource::List(list) => list.stars.iter().map(String::as_str).collect(),
        StarSource::Unknown => return Some(Unsupported::NoStar),
    };
    let counts: Vec<Option<usize>> = stars
        .iter()
        .map(|star| gd.bodies.star_classes.get(star).map(|c| c.planets.len()))
        .collect();
    if counts.iter().any(|count| count.is_none_or(|n| n == 0)) {
        return Some(Unsupported::NoStar);
    }
    let (fewest, most) = star_bodies(gd, init);
    let several = counts
        .into_iter()
        .flatten()
        .find(|&n| n > 1 && (fewest != n || most != n));
    if let Some(stars) = several {
        let blocks = match fewest == stars {
            true => most,
            false => fewest,
        };
        return Some(Unsupported::StarCount { blocks, stars });
    }
    let Some(star) = init
        .planets
        .iter()
        .find(|p| star_body(&gd.bodies, &p.class))
    else {
        return Some(Unsupported::NoStar);
    };
    match layout_stars(gd, init).is_empty() {
        true => Some(Unsupported::StarMismatch(star.class.written().to_owned())),
        false => None,
    }
}

/// How many star bodies `init`'s own blocks spawn, the fewest and the most: one for each
/// `class = star` block, and each instance of a block written as a star's class.
fn star_bodies(gd: &GameData, init: &Initializer) -> (usize, usize) {
    init.planets
        .iter()
        .filter(|p| star_body(&gd.bodies, &p.class))
        .map(|p| p.copies())
        .fold((0, 0), |(fewest, most), copies| {
            (fewest + copies.min as usize, most + copies.max as usize)
        })
}

/// The star classes `init` can give a system: its fixed class, or those of its list. A
/// star written as a planet class (`class = pc_m_giant_star`) keeps only the classes whose
/// star is that class, and when the layout names none, takes the install's that are:
/// `oasis_system` writes `sc_m` with a red giant, and so gives `sc_m_giant`. A list class of
/// several stars is kept when each star the layout writes as a class is that class's star in
/// the same place (`hostile_init_20` writes B, A and F, and so gives `sc_trinary_2`), and no
/// other class is taken in its place. A fixed class of several stars is kept as written, as
/// the game keeps Procyon's `sc_binary_8` (G and F) with its two F stars.
pub(crate) fn layout_stars<'g>(gd: &'g GameData, init: &Initializer) -> Vec<&'g StarClass> {
    let stars: Vec<&StarClass> = match star_source(gd, init) {
        StarSource::Fixed(fixed) if fixed.planets.len() > 1 => return vec![fixed],
        StarSource::Fixed(fixed) => vec![fixed],
        StarSource::List(list) => list
            .stars
            .iter()
            .filter_map(|star| gd.bodies.star_classes.get(star))
            .collect(),
        StarSource::Unknown => Vec::new(),
    };
    let written: Vec<Option<&str>> = init
        .planets
        .iter()
        .filter(|p| star_body(&gd.bodies, &p.class))
        .map(|p| p.class.named())
        .collect();
    let Some(&Some(class)) = written.first() else {
        if written.iter().all(Option::is_none) {
            return stars;
        }
        return stars
            .into_iter()
            .filter(|star| star.planets.len() == 1 || in_place(star, &written))
            .collect();
    };
    let is = |star: &&StarClass| star.planet_keys().eq([class]);
    let several = stars.iter().any(|star| star.planets.len() > 1);
    let agreeing: Vec<&StarClass> = stars
        .into_iter()
        .filter(|star| match star.planets.len() {
            1 => is(star),
            _ => in_place(star, &written),
        })
        .collect();
    match agreeing.is_empty() && !several {
        true => gd.bodies.star_classes.iter().filter(is).collect(),
        false => agreeing,
    }
}

/// Each star of `class` is the one `written` names in its place, a `class = star` block naming
/// none.
fn in_place(class: &StarClass, written: &[Option<&str>]) -> bool {
    class
        .planet_keys()
        .zip(written)
        .all(|(key, named)| named.is_none_or(|named| named == key))
}

/// What an initializer's `class` names.
pub(crate) enum StarSource<'g> {
    /// One star class.
    Fixed(&'g StarClass),
    /// A list the star class is drawn from.
    List(&'g StarList),
    /// Neither a star class nor a list of the install.
    Unknown,
}

/// What `init`'s `class` names; a star class wins over a list of the same key.
pub(crate) fn star_source<'g>(gd: &'g GameData, init: &Initializer) -> StarSource<'g> {
    let key = init.class.as_deref().unwrap_or_default();
    match (
        gd.bodies.star_classes.get(key),
        gd.bodies.star_lists.get(key),
    ) {
        (Some(fixed), _) => StarSource::Fixed(fixed),
        (None, Some(list)) => StarSource::List(list),
        (None, None) => StarSource::Unknown,
    }
}

/// `home_planet = yes` alone makes no colony of a body in an unowned system; the effects
/// that would are caught with the rest of the script. A converted layout's colonies and
/// pre-FTL civilisations are left out. What a star holds are its planets, which may have
/// moons.
fn body_unsupported(
    gd: &GameData,
    body: &InitPlanet,
    moon: bool,
    dropping: Dropping,
) -> Option<Unsupported> {
    let converted = dropping == Dropping::Converted;
    if !converted && (body.colony_owner.is_some() || (body.colonised && !body.home_planet)) {
        return Some(Unsupported::Colonised);
    }
    if !converted && body.pre_ftl {
        return Some(Unsupported::PreFtl);
    }
    if !drawable(&gd.bodies, &body.class) {
        return Some(Unsupported::Body(body.class.written().to_owned()));
    }
    if !body.moons.is_empty() && (moon || asteroid(&gd.bodies, &body.class)) {
        return Some(Unsupported::Moons);
    }
    let star = !moon && star_body(&gd.bodies, &body.class);
    body.moons
        .iter()
        .find_map(|child| body_unsupported(gd, child, !star, dropping))
}

/// A class the generator can give a body: the star, a class of the install, one of the
/// engine's random draws, or one of the install's planet lists.
fn drawable(bodies: &Bodies, class: &BodyClass) -> bool {
    let Some(key) = class.named() else {
        return true;
    };
    bodies.planet_classes.get(key).is_some()
        || bodies.planet_lists.get(key).is_some_and(|list| {
            list.iter()
                .any(|listed| bodies.planet_classes.get(listed).is_some())
        })
}

/// A fixed class no random draw gives, asteroids aside: a broken world, a black hole.
pub(crate) fn notable(bodies: &Bodies, class: &str) -> bool {
    bodies.planet_classes.get(class).is_some_and(|c| {
        !c.asteroid && (c.star || c.spawn_odds <= 0.0 || c.distance_from_sun.is_none())
    })
}

/// The DLC the layout's odds come to nothing without, every other DLC present: a
/// `factor = 0` on `has_distar = no` or `NOT = { host_has_dlc = … }`, or a base of 0 that
/// only `add = … host_has_dlc = …` raises.
pub(crate) fn required_dlc(gd: &GameData, init: &Initializer) -> Option<String> {
    let weight = init.usage_weight.as_ref()?;
    let mut named: Vec<String> = Vec::new();
    for modifier in &weight.modifiers {
        modifier.when.dlcs(&gd.scripted_triggers, &mut named);
    }
    named
        .into_iter()
        .find(|missing| odds_with(init, &Dlc::without(gd, missing)) <= 0.0)
}
