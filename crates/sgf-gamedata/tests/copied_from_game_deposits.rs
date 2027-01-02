//! Which zones and buildings the game takes away with a planet's last deposit of a kind, and
//! which districts and planet classes its caps treat apart: what the registries read, against a
//! reading of the install's files that shares none of their code.

use std::collections::{BTreeMap, BTreeSet};

use sgf_core::cst::Node;
use sgf_gamedata::GameData;
use sgf_gamedata::install::script::{find_deep, list_items};
use sgf_gamedata::registries::colony_needs::ColonyNeed;
use sgf_gamedata::registries::districts::DistrictCap;
use sgf_gamedata::registries::planet_classes::PlanetClassDef;

use crate::common;
use crate::copied_from_game::{Differences, Script, named, scripts, set};

const TRIGGERS: &str = "common/scripted_triggers";
const RESOURCE_TRIGGERS: [&str; 3] = [
    "has_rare_crystals_deposit",
    "has_volatile_motes_deposit",
    "has_exotic_gases_deposit",
];
/// Districts whose `potential` asks for a deposit. What the game does with one when the deposit
/// goes has not been seen, and its `convert_to` may make it another, so nothing says it goes.
const UNSEEN_DISTRICTS: [&str; 1] = ["district_crashed_slaver_ship"];
/// Zones only a habitat takes, where the trigger looks at the system and not at the deposits,
/// so what it asks of another class is no need the zone ever has.
const HABITAT_ZONES: &str = "zone_habitat_";

/// The deposits one of which a zone or building needs, and whether a habitat needs none.
type Need = (BTreeSet<String>, bool);

/// The deposits `node` asks for with [`RESOURCE_TRIGGERS`] or by name, where `wanted` says
/// whether it asks for them or for none of them.
fn asked(
    node: &Node,
    src: &[u8],
    triggers: &BTreeMap<String, Need>,
    (wanted, negated): (bool, bool),
    out: &mut Need,
) {
    for child in node.children() {
        let key = child.key_str(src).unwrap_or_default();
        if negated != wanted {
            if key == "has_deposit" {
                out.0.extend(child.scalar_str(src).map(str::to_owned));
            } else if let Some((deposits, habitats)) = triggers.get(key) {
                out.0.extend(deposits.iter().cloned());
                out.1 |= habitats;
            }
        }
        let not = matches!(key, "NOT" | "NOR");
        asked(child, src, triggers, (wanted, negated != not), out);
    }
}

/// What the triggers of each `has_*_deposit` look for.
fn resource_triggers() -> BTreeMap<String, Need> {
    let files = scripts(TRIGGERS);
    let read = |name: &str| {
        let (script, node) = named(&files, name).unwrap_or_else(|| panic!("no trigger {name}"));
        let mut need = Need::default();
        asked(
            node,
            &script.src,
            &BTreeMap::new(),
            (true, false),
            &mut need,
        );
        let mut habitat = Vec::new();
        find_deep(
            node,
            "planet_is_habitat_equivalent",
            &script.src,
            &mut habitat,
        );
        need.1 = !habitat.is_empty();
        (name.to_owned(), need)
    };
    RESOURCE_TRIGGERS.map(read).into()
}

/// A zone or building as its file and the shared zone script it takes in say it.
struct Placed {
    need: Need,
    sets: Vec<String>,
    admits_all: bool,
    excluded: Vec<String>,
}

fn placed(dir: &str, sets: &str, triggers: &BTreeMap<String, Need>) -> BTreeMap<String, Placed> {
    let shared = scripts("common/inline_scripts/zones");
    let mut out = BTreeMap::new();
    for script in scripts(dir) {
        for node in script.root.children() {
            let Some(key) = node.key_str(&script.src) else {
                continue;
            };
            let mut read: Vec<(&Node, &[u8])> = vec![(node, &script.src)];
            for call in node.find_all("inline_script", &script.src) {
                let path = call.find("script", &script.src);
                let path = path.and_then(|path| path.scalar_str(&script.src));
                let Some(path) = path.filter(|path| path.starts_with("zones/")) else {
                    continue;
                };
                let file = format!("common/inline_scripts/{path}.txt");
                let taken: Vec<&Script> = shared.iter().filter(|s| s.path == file).collect();
                assert_eq!(taken.len(), 1, "{key} takes in {file}");
                read.push((&taken[0].root, &taken[0].src));
            }
            let mut of = Placed {
                need: Need::default(),
                sets: Vec::new(),
                admits_all: false,
                excluded: Vec::new(),
            };
            for (node, src) in read {
                for potential in node.find_all("potential", src) {
                    asked(potential, src, triggers, (true, false), &mut of.need);
                }
                for destroy in node.find_all("destroy_trigger", src) {
                    let mut need = Need::default();
                    asked(destroy, src, triggers, (false, false), &mut need);
                    of.need.0.extend(need.0);
                    of.need.1 |= need.1;
                }
                of.sets.extend(list_items(node, sets, src));
                of.excluded
                    .extend(list_items(node, "excluded_building_sets", src));
                of.admits_all |= list_items(node, "included_buildings", src)
                    .iter()
                    .any(|item| item == "all");
            }
            out.insert(key.to_owned(), of);
        }
    }
    out
}

/// What each zone and building of the install needs: what its own triggers ask for, or for a
/// building with none, what every zone that takes it does.
fn the_games_needs() -> BTreeMap<String, Need> {
    let triggers = resource_triggers();
    let zones = placed("common/zones", "included_building_sets", &triggers);
    let buildings = placed("common/buildings", "building_sets", &triggers);
    let mut out = BTreeMap::new();
    for (key, building) in &buildings {
        if !building.need.0.is_empty() {
            out.insert(key.clone(), building.need.clone());
            continue;
        }
        let takes = |zone: &&Placed| {
            building.sets.iter().any(|set| zone.sets.contains(set))
                || (zone.admits_all && !building.sets.iter().any(|set| zone.excluded.contains(set)))
        };
        let mut taking = zones.values().filter(takes).map(|zone| &zone.need);
        if let Some(need) = taking.next().filter(|need| !need.0.is_empty())
            && taking.all(|other| other == need)
        {
            out.insert(key.clone(), need.clone());
        }
    }
    let zones = zones
        .into_iter()
        .filter(|(key, zone)| !zone.need.0.is_empty() && !key.starts_with(HABITAT_ZONES));
    out.extend(zones.map(|(key, zone)| (key, zone.need)));
    out
}

/// The planet classes whose district set is one of `sets`.
fn with_district_set(gd: &GameData, sets: &[String]) -> BTreeSet<String> {
    let of = |class: &&PlanetClassDef| {
        (class.district_set.as_ref()).is_some_and(|set| sets.contains(set))
    };
    let classes = gd.bodies.planet_classes.iter().filter(of);
    classes.map(|class| class.key.clone()).collect()
}

/// Every value `trigger` gives `key`.
fn looked_for(trigger: &str, key: &str) -> Vec<String> {
    let triggers = scripts(TRIGGERS);
    let (script, node) = named(&triggers, trigger).expect("a trigger");
    let mut values = Vec::new();
    find_deep(node, key, &script.src, &mut values);
    let values = values
        .iter()
        .filter_map(|node| node.scalar_str(&script.src));
    values.map(str::to_owned).collect()
}

#[test]
fn the_deposits_zones_and_buildings_need_are_the_games() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let habitats = with_district_set(
        gd,
        &looked_for("planet_is_habitat_equivalent", "uses_district_set"),
    );
    let mut ours: BTreeMap<String, Need> = BTreeMap::new();
    let elsewhere = |need: &&ColonyNeed| !need.key.starts_with(HABITAT_ZONES);
    for need in gd.bodies.colony_needs.iter().filter(elsewhere) {
        let on_habitats = need.classes.iter().any(|class| habitats.contains(class));
        let found = (need.deposits.clone(), !on_habitats);
        let earlier = ours.insert(need.key.clone(), found);
        assert_eq!(earlier, None, "{} needs one set of deposits", need.key);
    }
    let game = the_games_needs();
    let mut found = Differences::of("what a zone or building needs");
    found.maps("the needs", &ours, &game);
    let triggers = resource_triggers();
    let districts = placed("common/districts", "included_building_sets", &triggers);
    let asking = districts.iter().filter(|(_, d)| !d.need.0.is_empty());
    let asking = set(asking.map(|(key, _)| key));
    found.sets("UNSEEN_DISTRICTS", &set(UNSEEN_DISTRICTS), &asking);
    found.none();
}

#[test]
fn a_mote_harvester_needs_one_of_the_deposits_the_game_lists() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let harvester = |need: &&ColonyNeed| need.key == "building_mote_harvesters";
    let needs: Vec<&ColonyNeed> = gd.bodies.colony_needs.iter().filter(harvester).collect();
    let [need] = needs[..] else {
        panic!("{needs:?}");
    };
    let motes = [
        "d_dust_caverns",
        "d_dust_desert",
        "d_explosive_atmosphere",
        "d_industrial_sector",
        "d_particle_storm_3_motes",
        "d_volcanic_stifling_atmosphere",
    ];
    assert_eq!(need.deposits, motes.map(str::to_owned).into());
    assert!(need.classes.contains("pc_desert"));
    assert!(!need.classes.contains("pc_habitat"));
}

#[test]
fn a_deposits_district_caps_are_the_games() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut pools: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut every = BTreeSet::new();
    for script in scripts("common/districts") {
        for node in script.root.children() {
            let Some(key) = node
                .key_str(&script.src)
                .filter(|_| !node.children().is_empty())
            else {
                continue;
            };
            every.insert(key.to_owned());
            let cap = node.find("shared_capacity_modifier", &script.src);
            let cap = cap.and_then(|cap| cap.scalar_str(&script.src));
            let pool = pools.entry(cap.unwrap_or(key).to_owned()).or_default();
            pool.insert(key.to_owned());
        }
    }
    let caps = |deposit: &str| -> Vec<DistrictCap> {
        let views = gd.deposit_type_views(&[deposit.to_owned()]);
        views[0].district_caps.clone()
    };
    let as_set = |keys: &[String]| -> BTreeSet<String> { keys.iter().cloned().collect() };

    let [waterfalls] = &caps("d_rushing_waterfalls")[..] else {
        panic!("one cap");
    };
    assert_eq!(waterfalls.key, "district_generator_max_add");
    assert_eq!(waterfalls.district.as_deref(), Some("district_generator"));
    assert_eq!(as_set(&waterfalls.counts), pools["district_generator"]);
    assert!(as_set(&waterfalls.counts).contains("district_geothermal"));
    let uncapped = "is_generator_district_uncapped";
    let mut classes = with_district_set(gd, &looked_for(uncapped, "uses_district_set"));
    classes.extend(looked_for(uncapped, "is_planet_class"));
    assert_eq!(as_set(&waterfalls.uncapped), classes);
    assert!(classes.contains("pc_volcanic"));

    let [any] = &caps("d_mountain_range")[..] else {
        panic!("one cap");
    };
    assert_eq!(
        (any.key.as_str(), &any.district),
        ("planet_max_districts_add", &None)
    );
    assert_eq!(as_set(&any.counts), every);
    assert_eq!(any.uncapped, Vec::<String>::new());
}
