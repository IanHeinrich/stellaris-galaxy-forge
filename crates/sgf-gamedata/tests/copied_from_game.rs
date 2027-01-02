//! What the editor copies by hand from the game's files, compared with the player's install, so
//! that an update which renames or changes one fails here and not in a save. This file holds the
//! defines, the names an edit writes or looks for, the council seats and the stories of paragons;
//! `copied_from_game_start.rs` what the start of a game rolls and what a scenario names, and
//! `copied_from_game_deposits.rs` the app's own tables.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use sgf_core::cst::Node;
use sgf_core::emit::{DEFAULT_TIER, OUTPOST_LEVEL, PENDING_TRAITS};
use sgf_core::entity::{event_story, trait_progress, trait_story};
use sgf_core::format::save::ring_world::BASE_RING;
use sgf_core::format::save::{
    BODY_FLAGS, BYPASS_KINDS, CAPITAL_ARKSHIP, DELETED_BYPASS_KINDS, DISCOVERY_DAYS, HABITAT,
    HALL_FLAGS, HAS_HABITAT, ORBITAL_RING_LEVEL, ORBITAL_TYPES, OUTPOST_SIZE, SHROUD_TUNNEL,
    START_YEAR,
};
use sgf_core::ops::{NewParagon, SPAWN_BUFFER, TECH_PROGRESS_SITUATION};
use sgf_core::prepare::RANDOM_START_DISTANCE;
use sgf_core::views::government::{RULER_SEAT, STANDARD_SEATS, standard_seat};
use sgf_gamedata::GameData;
use sgf_gamedata::construction::layout::CLEARING_NOOPS;
use sgf_gamedata::construction::scenario_megastructure_fits::SHROUD_SEAL;
use sgf_gamedata::empires::paragons::{COUNTERS, ParagonOffer};
use sgf_gamedata::generate::body_effects::HOME_EFFECTS;
use sgf_gamedata::install::discovery::find_install;
use sgf_gamedata::install::script::{find_deep, parse_file};
use sgf_gamedata::registries::civics::START_ONLY;
use sgf_gamedata::registries::defines::{
    DepositDefines, GraphicsDefines, LeaderPicks, VANILLA_ETHIC_POINTS, VANILLA_SPACE_SCALE_MULT,
};

use crate::common;

/// The seats of a gestalt empire's council in 3.9, which 4.x renamed.
const OLD_SEATS: [&str; 4] = [
    "councilor_gestalt_admiral",
    "councilor_gestalt_general",
    "councilor_gestalt_governor",
    "councilor_gestalt_scientist",
];
/// The seats a story or an enclave brings, which no civic does either.
const STORY_SEATS: [&str; 8] = [
    "councilor_corporate_head_treasure_hunter",
    "councilor_curator_archivist",
    "councilor_enclave_trader",
    "councilor_head_treasure_hunter",
    "councilor_master_salvager",
    "councilor_mindwarden",
    "councilor_shroudwalker_teacher",
    "councilor_warden_of_the_citadel",
];
/// What a civic could write in 3.x and none does in 4.6.
const OLD_CIVIC_KEYS: [&str; 1] = ["homeworld"];
/// What a leader the editor refuses writes when they are hired: Azaryn's stands on herself, so
/// she takes it with her and needs no row.
const REFUSED_VARIABLES: [&str; 1] = ["azaryn_nuclei_variable"];

/// A script file of the install, `path` being its place in it with forward slashes.
pub(crate) struct Script {
    pub(crate) path: String,
    pub(crate) root: Node,
    pub(crate) src: Arc<[u8]>,
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("a folder entry").path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "txt") {
            out.push(path);
        }
    }
}

/// The script files below the install's folder `dir`, in order. Its notes to modders are left
/// out, being the files that don't parse.
pub(crate) fn scripts(dir: &str) -> Vec<Script> {
    let install = find_install(None).expect("an install");
    let mut paths = Vec::new();
    files(&install.join(dir), &mut paths);
    paths.sort();
    let read = |path: &PathBuf| {
        let (root, src) = parse_file(path, &mut Vec::new())?;
        let path = path.strip_prefix(&install).expect("a path in the install");
        let path = path.to_string_lossy().replace('\\', "/");
        Some(Script { path, root, src })
    };
    let read: Vec<Script> = paths.iter().filter_map(read).collect();
    assert!(!read.is_empty(), "{dir} holds scripts");
    read
}

/// The definition `name` at the top level of `scripts`.
pub(crate) fn named<'s>(scripts: &'s [Script], name: &str) -> Option<(&'s Script, &'s Node)> {
    let mut found = scripts
        .iter()
        .filter_map(|s| Some((s, s.root.find(name, &s.src)?)));
    found.next()
}

/// The values of every `key` in `node`, however deep.
pub(crate) fn values(node: &Node, key: &str, src: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    find_deep(node, key, src, &mut found);
    let texts = found.iter().filter_map(|node| node.text(src));
    texts.map(|text| text.into_owned()).collect()
}

/// Everything of ours that isn't the game's, told at once.
pub(crate) struct Differences {
    what: &'static str,
    found: Vec<String>,
}

impl Differences {
    pub(crate) fn of(what: &'static str) -> Self {
        let found = Vec::new();
        Self { what, found }
    }

    pub(crate) fn add(&mut self, difference: String) {
        self.found.push(difference);
    }

    pub(crate) fn same<T: PartialEq + Debug>(&mut self, name: &str, ours: &T, game: &T) {
        if ours != game {
            self.add(format!("{name}: ours {ours:?}, the game's {game:?}"));
        }
    }

    pub(crate) fn sets(&mut self, name: &str, ours: &BTreeSet<String>, game: &BTreeSet<String>) {
        for key in ours.difference(game) {
            self.add(format!("{name}: {key} is ours and not the game's"));
        }
        for key in game.difference(ours) {
            self.add(format!("{name}: {key} is the game's and not ours"));
        }
    }

    pub(crate) fn maps<T: PartialEq + Debug>(
        &mut self,
        name: &str,
        ours: &BTreeMap<String, T>,
        game: &BTreeMap<String, T>,
    ) {
        let keys: BTreeSet<&String> = ours.keys().chain(game.keys()).collect();
        for key in keys {
            self.same(&format!("{name} {key}"), &ours.get(key), &game.get(key));
        }
    }

    pub(crate) fn none(self) {
        let Self { what, found } = self;
        assert!(found.is_empty(), "{what}:\n  {}", found.join("\n  "));
    }
}

pub(crate) fn set<S: AsRef<str>>(names: impl IntoIterator<Item = S>) -> BTreeSet<String> {
    names
        .into_iter()
        .map(|name| name.as_ref().to_owned())
        .collect()
}

/// Each `key = value` the scripts of `common` and `events` write, whatever block it is in.
pub(crate) static PAIRS: LazyLock<BTreeSet<(String, String)>> = LazyLock::new(|| {
    fn walk(node: &Node, src: &[u8], out: &mut BTreeSet<(String, String)>) {
        for child in node.children() {
            if let (Some(key), Some(value)) = (child.key_str(src), child.text(src)) {
                out.insert((key.to_owned(), value.into_owned()));
            }
            walk(child, src, out);
        }
    }
    let mut out = BTreeSet::new();
    for script in ["common", "events"].into_iter().flat_map(scripts) {
        walk(&script.root, &script.src, &mut out);
    }
    out
});

/// Whether a script writes `value` for one of `keys`.
pub(crate) fn written(keys: &[&str], value: &str) -> bool {
    let pair = |key: &&str| PAIRS.contains(&((*key).to_owned(), value.to_owned()));
    keys.iter().any(pair)
}

#[test]
fn the_defines_the_editor_copies_are_the_games() {
    if common::INSTALL.is_none() {
        return;
    }
    let GraphicsDefines {
        system_radius,
        hyperlane_thickness,
        influence_max_distance_factor,
        ownerless_system_radius,
        ownerless_hyperlane_thickness,
        ownerless_influence_max_distance_factor,
        moon_scale,
        name_min_width,
        body_scale: _,
    } = GraphicsDefines::default();
    let diplomacy = sgf_gamedata::registries::defines::DiplomacyDefines::VANILLA;
    let LeaderPicks {
        options,
        options_without_paragons,
        destiny_options,
        subclass_level,
        destiny_level,
        top_level,
        first_traits,
    } = LeaderPicks::default();
    let DepositDefines {
        min_blocked,
        min_unblocked,
        colony,
        non_colony,
        abundance_default,
        abundance_max,
    } = DepositDefines::default();
    let count = |n: usize| f64::from(u32::try_from(n).expect("a small count"));
    let ours = [
        (
            "NCamera",
            "SYSTEM_SPACE_SCALE_MULT",
            VANILLA_SPACE_SCALE_MULT,
        ),
        ("NGraphics", "BORDER_SYSTEM_RADIUS", system_radius),
        (
            "NGraphics",
            "BORDER_HYPERLANE_THICKNESS",
            hyperlane_thickness,
        ),
        (
            "NGraphics",
            "BORDER_INFLUENCE_MAX_DISTANCE_FACTOR",
            influence_max_distance_factor,
        ),
        (
            "NGraphics",
            "BORDER_OWNERLESS_SYSTEM_RADIUS",
            ownerless_system_radius,
        ),
        (
            "NGraphics",
            "BORDER_OWNERLESS_HYPERLANE_THICKNESS",
            ownerless_hyperlane_thickness,
        ),
        (
            "NGraphics",
            "BORDER_OWNERLESS_INFLUENCE_MAX_DISTANCE_FACTOR",
            ownerless_influence_max_distance_factor,
        ),
        ("NGraphics", "MOON_SCALE", moon_scale),
        ("NGraphics", "MAPNAME_BORDER_MIN_SIZE", name_min_width),
        ("NGameplay", "MIN_BLOCKED_DEPOSITS", min_blocked),
        ("NGameplay", "MIN_UNBLOCKED_DEPOSITS", min_unblocked),
        ("NGameplay", "COLONY_DEPOSITS_FIXED_BASE", colony.fixed_base),
        (
            "NGameplay",
            "COLONY_DEPOSITS_RANDOM_BASE",
            colony.random_base,
        ),
        (
            "NGameplay",
            "COLONY_DEPOSITS_FIXED_FROM_SIZE",
            colony.fixed_from_size,
        ),
        (
            "NGameplay",
            "COLONY_DEPOSITS_RANDOM_FROM_SIZE",
            colony.random_from_size,
        ),
        (
            "NGameplay",
            "NON_COLONY_DEPOSITS_FIXED_BASE",
            non_colony.fixed_base,
        ),
        (
            "NGameplay",
            "NON_COLONY_DEPOSITS_RANDOM_BASE",
            non_colony.random_base,
        ),
        (
            "NGameplay",
            "NON_COLONY_DEPOSITS_FIXED_FROM_SIZE",
            non_colony.fixed_from_size,
        ),
        (
            "NGameplay",
            "NON_COLONY_DEPOSITS_RANDOM_FROM_SIZE",
            non_colony.random_from_size,
        ),
        ("NGameplay", "RESOURCE_ABUNDANCE_DEFAULT", abundance_default),
        ("NGameplay", "RESOURCE_ABUNDANCE_MAX", abundance_max),
        (
            "NGameplay",
            "DEFAULT_TRAIT_OPTIONS_ON_LEVEL_UP",
            count(options),
        ),
        (
            "NGameplay",
            "NON_PARAGON_TRAIT_OPTIONS_ON_LEVEL_UP",
            count(options_without_paragons),
        ),
        (
            "NGameplay",
            "NUM_DESTINY_TRAIT_OPTIONS",
            count(destiny_options),
        ),
        (
            "NGameplay",
            "LEADER_SUBCLASS_CHOICE_LEVEL",
            subclass_level.into(),
        ),
        (
            "NGameplay",
            "LEADER_DESTINY_CHOICE_LEVEL",
            destiny_level.into(),
        ),
        ("NGameplay", "LEADER_MAX_SKILL_CAP", top_level.into()),
        ("NGameplay", "ETHOS_MAX_POINTS", VANILLA_ETHIC_POINTS.into()),
        ("NGameplay", "TRUCE_YEARS", diplomacy.truce_years.into()),
        ("NGameplay", "OPINION_EXCELLENT", diplomacy.excellent),
        ("NGameplay", "OPINION_GOOD", diplomacy.good),
        ("NGameplay", "OPINION_POOR", diplomacy.poor),
        ("NGameplay", "OPINION_TERRIBLE", diplomacy.terrible),
        ("NGameplay", "START_YEAR", START_YEAR.into()),
        ("NGameplay", "RANDOM_START_DISTANCE", RANDOM_START_DISTANCE),
        ("NGameplay", "SPAWN_SYSTEM_BUFFER_DISTANCE", SPAWN_BUFFER),
        (
            "NGameplay",
            "ARCHAEOLOGICAL_SITE_DISCOVERY_DAYS",
            DISCOVERY_DAYS.into(),
        ),
    ];
    let files = scripts("common/defines");
    let game = |block: &str, name: &str| {
        let (script, node) = named(&files, block)?;
        node.find(name, &script.src)?.scalar_str(&script.src)
    };
    let mut found = Differences::of("the defines");
    for (block, name, value) in ours {
        let theirs = game(block, name).and_then(|text| text.parse::<f64>().ok());
        found.same(&format!("{block}.{name}"), &Some(value), &theirs);
    }
    found.same(
        "NGameplay.STARBASE_BASE_LEVEL",
        &Some(OUTPOST_LEVEL),
        &game("NGameplay", "STARBASE_BASE_LEVEL").map(|text| text.trim_matches('"')),
    );
    let (script, gameplay) = named(&files, "NGameplay").expect("NGameplay");
    let levels = gameplay.find("LEADER_TRAIT_SELECTION_LEVELS", &script.src);
    let levels = levels.map_or(&[][..], Node::children).iter();
    let at_first = levels.filter(|level| level.scalar_str(&script.src) == Some("1"));
    found.same(
        "LEADER_TRAIT_SELECTION_LEVELS at level 1",
        &first_traits,
        &at_first.count(),
    );
    found.none();
}

#[test]
fn the_names_an_edit_writes_or_looks_for_are_the_games() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut found = Differences::of("names the install doesn't have");
    let mut needs = |what: &str, name: &str, holds: bool| {
        if !holds {
            found.add(format!("{what} {name}"));
        }
    };
    for flag in BODY_FLAGS.into_iter().chain(HALL_FLAGS).chain([HABITAT]) {
        let sets = ["set_planet_flag", "set_carrier_flag"];
        needs("a planet flag it sets:", flag, written(&sets, flag));
    }
    needs(
        "a star flag it sets:",
        HAS_HABITAT,
        written(&["set_star_flag"], HAS_HABITAT),
    );
    for variable in COUNTERS.into_iter().chain([PENDING_TRAITS]) {
        let holds = written(&["which"], variable);
        needs("a variable of a new leader:", variable, holds);
    }
    let seal = written(&[SHROUD_SEAL], "yes");
    needs("a key of a megastructure:", SHROUD_SEAL, seal);
    for kind in BYPASS_KINDS
        .into_iter()
        .chain(DELETED_BYPASS_KINDS)
        .chain([SHROUD_TUNNEL])
    {
        needs(
            "a bypass:",
            kind,
            gd.structures.bypasses.get(kind).is_some(),
        );
    }
    for kind in ORBITAL_TYPES {
        needs(
            "a megastructure:",
            kind,
            gd.structures.megastructures.get(kind).is_some(),
        );
    }
    for effect in HOME_EFFECTS.into_iter().chain(CLEARING_NOOPS) {
        needs(
            "a scripted effect:",
            effect,
            gd.scripts.effect(effect).is_some(),
        );
    }
    needs(
        "a leader tier:",
        DEFAULT_TIER,
        gd.leaders.leader_tiers.get(DEFAULT_TIER).is_some(),
    );
    needs(
        "a ship size:",
        OUTPOST_SIZE,
        gd.structures.ship_sizes.get(OUTPOST_SIZE).is_some(),
    );
    for (dir, what, name) in [
        ("common/starbase_types", "a starbase type:", CAPITAL_ARKSHIP),
        ("common/situations", "a situation:", TECH_PROGRESS_SITUATION),
    ] {
        needs(what, name, named(&scripts(dir), name).is_some());
    }
    let civics = scripts("common/governments/civics");
    for key in START_ONLY {
        let writes = |s: &Script| {
            let mut civics = s.root.children().iter();
            civics.any(|civic| civic.find(key, &s.src).is_some())
        };
        let old = OLD_CIVIC_KEYS.contains(&key);
        needs("a key of a civic:", key, old != civics.iter().any(writes));
    }
    found.none();

    let rings = scripts("common/starbase_levels")
        .into_iter()
        .find(|script| script.path.ends_with("/02_orbital_ring_levels.txt"))
        .expect("the orbital rings' levels");
    let levels = rings
        .root
        .children()
        .iter()
        .filter_map(|n| n.key_str(&rings.src));
    let levels: Vec<&str> = levels.filter(|key| !key.starts_with('@')).collect();
    assert_eq!(levels.len(), 3, "{levels:?}");
    for level in levels {
        assert!(
            level.starts_with(ORBITAL_RING_LEVEL),
            "{level} is an orbital ring's level and doesn't start with {ORBITAL_RING_LEVEL}"
        );
    }
}

#[test]
fn the_ring_world_the_editor_knows_is_the_one_the_games_chain_builds() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let (radius, flags) = BASE_RING;
    let rings: Vec<f64> = gd.ring_flags().iter().map(|ring| ring.radius).collect();
    assert_eq!(rings, [radius]);
    // The last section takes the section flags off, so they are only in the script.
    let chain = scripts("common/megastructures").into_iter();
    let mut chain = chain.filter(|script| script.path.ends_with("/00_ring_world.txt"));
    let chain = chain.next().expect("the ring world's chain");
    let sets = set(values(&chain.root, "set_star_flag", &chain.src));
    let mut found = Differences::of("BASE_RING");
    found.sets("the system flags", &set(flags), &sets);
    found.none();
}

#[test]
fn the_council_seats_no_civic_brings_are_the_games() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let seats = gd
        .leaders
        .council_positions
        .iter()
        .filter(|seat| seat.civic.is_none());
    let seats = set(seats.map(|seat| &seat.key));
    let (rulers, seats): (BTreeSet<String>, BTreeSet<String>) = seats
        .into_iter()
        .partition(|seat| seat.starts_with(RULER_SEAT));
    assert!(
        !rulers.is_empty(),
        "a ruler's seat starts with {RULER_SEAT}"
    );
    assert!(rulers.iter().all(|seat| standard_seat(seat)));
    let mut found = Differences::of("the council seats");
    let ours = STANDARD_SEATS
        .iter()
        .filter(|seat| !OLD_SEATS.contains(seat));
    let ours = set(ours.chain(&STORY_SEATS));
    found.sets("STANDARD_SEATS", &ours, &seats);
    found.none();
}

/// Every paragon an add offers, with the name the install gives them.
fn offered(gd: &GameData) -> Vec<(String, NewParagon)> {
    let mut out = Vec::new();
    for view in gd.paragon_views() {
        for version in view.versions {
            if let ParagonOffer::Add { paragon, .. } = version.offer {
                out.push((view.key.clone(), *paragon));
            }
        }
    }
    out
}

/// The variables `node` writes, and those of the scripted effects it runs and, where `fires`, of
/// the events it fires.
fn writes(
    gd: &GameData,
    (node, src): (&Node, &[u8]),
    fires: bool,
    seen: &mut BTreeSet<String>,
    out: &mut BTreeSet<String>,
) {
    for child in node.children() {
        let key = child.key_str(src).unwrap_or_default();
        if key.ends_with("_variable") && key != "check_variable" {
            let name = child.find("which", src).and_then(|n| n.scalar_str(src));
            out.extend(name.map(str::to_owned));
        }
        if let Some(effect) = gd.scripts.effect(key)
            && seen.insert(key.to_owned())
        {
            writes(gd, (&effect.node, &effect.src), fires, seen, out);
        }
        let id = child.find("id", src).filter(|_| key.ends_with("_event"));
        if let Some(id) = id.and_then(|id| id.scalar_str(src))
            && fires
            && let Some(at) = gd.scripts.event(id)
            && let Some(parsed) = gd.scripts.parsed(&at.file)
            && let Some(event) = parsed.at(at.offset)
        {
            writes(gd, (event, &parsed.src), false, seen, out);
        }
        writes(gd, (child, src), fires, seen, out);
    }
}

/// The variables every window that offers a leader writes, a refused one's too, but for those
/// any new leader can have.
fn written_on_hire(gd: &GameData) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for script in scripts("events") {
        for event in script.root.children() {
            let mut options = event.find_all("option", &script.src);
            if options.any(|option| values(option, "tag", &script.src) == ["hire_leader"]) {
                let window = (event, &script.src[..]);
                writes(gd, window, true, &mut BTreeSet::new(), &mut out);
            }
        }
    }
    let any = |name: &String| COUNTERS.contains(&name.as_str()) || name == PENDING_TRAITS;
    out.retain(|name| !any(name));
    out
}

/// A leader the game adds with a variable of their own has to be given a row, or their progress
/// is lost when they change empire.
#[test]
fn a_paragon_who_counts_has_the_games_names_for_it() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut found = Differences::of("TRAIT_PROGRESS");
    let mut counting = BTreeSet::new();
    for (name, paragon) in offered(gd) {
        let traits: Vec<&str> = paragon.traits.iter().map(String::as_str).collect();
        let row = trait_progress(&traits);
        let variables: Vec<&str> = paragon.variables.iter().map(|v| v.name.as_str()).collect();
        if variables.is_empty() {
            if let Some(row) = row {
                found.add(format!(
                    "{name} counts nothing, and has a row for {}",
                    row.variable
                ));
            }
            continue;
        }
        let Some(row) = row else {
            found.add(format!(
                "{name} counts {variables:?} and has no row for {traits:?}"
            ));
            continue;
        };
        counting.insert(row.variable);
        found.same(
            &format!("{name}'s variable"),
            &vec![row.variable],
            &variables,
        );
        let deposits: Vec<&str> = paragon
            .capital_deposits
            .iter()
            .map(String::as_str)
            .collect();
        let ours: Vec<&str> = row.capital_deposit.into_iter().collect();
        found.same(&format!("{name}'s capital deposit"), &ours, &deposits);
        if !paragon
            .country_flags
            .iter()
            .any(|flag| flag == row.country_flag)
        {
            found.add(format!(
                "{name}'s flag: ours {}, the game sets {:?}",
                row.country_flag, paragon.country_flags
            ));
        }
    }
    found.same("rows the game has a leader for", &3, &counting.len());
    let ours = set(counting.into_iter().chain(REFUSED_VARIABLES));
    found.sets("what hiring writes", &ours, &written_on_hire(gd));
    found.none();
}

#[test]
fn the_stories_of_paragons_go_by_the_games_flags_and_events() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let events = scripts("events");
    let mut found = Differences::of("the stories of paragons");

    let keides = trait_story(&["leader_trait_legendary_far_from_home"]).expect("Keides' story");
    let mut starts = BTreeSet::new();
    for script in &events {
        for event in script.root.children() {
            let Some(trigger) = event.find("trigger", &script.src) else {
                continue;
            };
            let asks = values(trigger, "has_trait", &script.src);
            if asks.iter().any(|key| key == keides.trait_key) {
                let stops = set(values(trigger, "has_country_flag", &script.src));
                let sets = set(values(event, "set_country_flag", &script.src));
                starts.extend(stops.intersection(&sets).cloned());
            }
        }
    }
    found.sets("Keides' country flags", &set(keides.country_flags), &starts);
    if !gd
        .scripts
        .global_flag_writes(keides.global_flag)
        .iter()
        .any(|site| site.verb == "set_global_flag")
    {
        found.add(format!(
            "nothing sets the global flag {}",
            keides.global_flag
        ));
    }

    for leader_flag in ["nomadic_naturalist", "nomadic_princess"] {
        let story = event_story(&[leader_flag]).expect("a story");
        for flag in story.told_flags.iter().chain([&story.country_flag]) {
            if !written(&["set_country_flag"], flag) {
                found.add(format!(
                    "{leader_flag}: nothing sets the country flag {flag}"
                ));
            }
        }
        let ends = written(&["remove_country_flag"], story.country_flag);
        let what = format!("{leader_flag}: {} is taken off", story.country_flag);
        found.same(&what, &story.flag_ends_with_them, &ends);
        let begins = gd.scripts.event(story.event).and_then(|at| {
            let parsed = gd.scripts.parsed(&at.file)?;
            let event = parsed.at(at.offset)?;
            let mut chains = Vec::new();
            find_deep(event, "begin_event_chain", &parsed.src, &mut chains);
            let chains = chains
                .iter()
                .filter_map(|c| c.find("event_chain", &parsed.src));
            let chains = chains.filter_map(|chain| chain.scalar_str(&parsed.src));
            Some(set(chains))
        });
        let what = format!("{leader_flag}: the chains {} begins", story.event);
        found.same(&what, &Some(set(story.chain)), &begins);
    }
    found.none();
}
