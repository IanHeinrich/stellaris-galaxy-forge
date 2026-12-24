//! The tables `app/src/lib/details/depositWarnings.ts` copies from the install: which zones and
//! buildings the game takes away with a planet's last deposit of a kind, and which districts and
//! planet classes its caps treat apart.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use sgf_core::cst::Node;
use sgf_gamedata::install::script::{find_deep, list_items};

use crate::common;
use crate::copied_from_game::{Differences, Script, named, scripts, set};

const SOURCE: &str = "app/src/lib/details/depositWarnings.ts";
const TRIGGERS: &str = "common/scripted_triggers";
const RESOURCE_TRIGGERS: [&str; 3] = [
    "has_rare_crystals_deposit",
    "has_volatile_motes_deposit",
    "has_exotic_gases_deposit",
];
/// Districts whose `potential` asks for a deposit. What the game does with one when the deposit
/// goes has not been seen, and its `convert_to` may make it another, so no warning names it.
const UNSEEN_DISTRICTS: [&str; 1] = ["district_crashed_slaver_ship"];
/// A flag for mods in the trigger, which the editor doesn't read.
const MODDERS_FLAG: (&str, &str) = ("has_carrier_flag", "uncapped_generator_districts");
/// Zones only a habitat takes, where the trigger looks at the system and not at the deposits.
const HABITAT_ZONES: &str = "zone_habitat_";

/// The deposits one of which a zone or building needs, and whether a habitat needs none.
type Need = (BTreeSet<String>, bool);

/// The text of `const <name>` in the app's file, up to the line that closes it.
fn table(source: &str, name: &str) -> String {
    let start = source.find(&format!("const {name}"));
    let from = &source[start.unwrap_or_else(|| panic!("{SOURCE} has no {name}"))..];
    let from = &from[from.find("= ").expect("a value")..];
    let end = from.find(";\n").expect("an end");
    from[..end].to_owned()
}

/// Every string of `text`, in order.
fn strings(text: &str) -> Vec<String> {
    text.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

fn our_needs(source: &str) -> BTreeMap<String, Need> {
    let mut out = BTreeMap::new();
    for row in table(source, "NEEDS").split("deposits:").skip(1) {
        let (deposits, rest) = row.split_once("needed:").expect("a needed list");
        for key in strings(rest) {
            let need = (
                strings(deposits).into_iter().collect(),
                rest.contains("strategic: true"),
            );
            assert!(
                out.insert(key.clone(), need).is_none(),
                "{key} is listed twice"
            );
        }
    }
    out
}

fn our_shared_caps(source: &str) -> BTreeMap<String, String> {
    let rows = table(source, "SHARED_CAP");
    let rows = rows.lines().filter_map(|line| line.trim().split_once(": "));
    rows.map(|(key, cap)| (key.to_owned(), strings(cap).remove(0)))
        .collect()
}

fn our_classes(source: &str, name: &str) -> BTreeSet<String> {
    strings(&table(source, name)).into_iter().collect()
}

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

fn source() -> String {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::read_to_string(repo.join(SOURCE)).expect("the app's file reads")
}

#[test]
fn the_deposits_zones_and_buildings_need_are_the_games() {
    if common::INSTALL.is_none() {
        return;
    }
    let ours = our_needs(&source());
    let game = the_games_needs();
    let mut found = Differences::of(SOURCE);
    found.maps("NEEDS", &ours, &game);
    let triggers = resource_triggers();
    let districts = placed("common/districts", "included_building_sets", &triggers);
    let asking = districts.iter().filter(|(_, d)| !d.need.0.is_empty());
    let asking = set(asking.map(|(key, _)| key));
    found.sets("UNSEEN_DISTRICTS", &set(UNSEEN_DISTRICTS), &asking);
    found.none();
}

#[test]
fn the_caps_and_classes_the_deposit_warnings_treat_apart_are_the_games() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let source = source();
    let mut found = Differences::of(SOURCE);

    let mut caps = BTreeMap::new();
    for script in scripts("common/districts") {
        for node in script.root.children() {
            let key = node.key_str(&script.src).unwrap_or_default();
            let cap = node.find("shared_capacity_modifier", &script.src);
            if let Some(cap) = cap.and_then(|cap| cap.scalar_str(&script.src))
                && cap != key
            {
                caps.insert(key.to_owned(), cap.to_owned());
            }
        }
    }
    found.maps("SHARED_CAP", &our_shared_caps(&source), &caps);

    let with_district_set = |sets: &[String]| -> BTreeSet<String> {
        let classes = gd.planet_classes.iter();
        classes
            .filter(|class| {
                class
                    .district_set
                    .as_ref()
                    .is_some_and(|set| sets.contains(set))
            })
            .map(|class| class.key.clone())
            .collect()
    };
    let triggers = scripts(TRIGGERS);
    let looked_for = |trigger: &str, key: &str| -> Vec<String> {
        let (script, node) = named(&triggers, trigger).expect("a trigger");
        let mut values = Vec::new();
        find_deep(node, key, &script.src, &mut values);
        let values = values
            .iter()
            .filter_map(|node| node.scalar_str(&script.src));
        values.map(str::to_owned).collect()
    };
    let uncapped = "is_generator_district_uncapped";
    let (script, node) = named(&triggers, uncapped).expect("a trigger");
    let any = node.find("OR", &script.src).expect("its conditions");
    assert_eq!(node.children().len(), 1, "{uncapped} is one list");
    let conditions: Vec<(&str, &str)> = (any.children().iter())
        .map(|n| (n.key_str(&script.src), n.scalar_str(&script.src)))
        .map(|(key, value)| (key.expect("a key"), value.expect("a value")))
        .collect();
    let known = [
        ("is_planet_class", "pc_volcanic"),
        ("uses_district_set", "shattered_ring_world"),
        MODDERS_FLAG,
    ];
    found.same(uncapped, &known.to_vec(), &conditions);
    let mut classes = with_district_set(&looked_for(uncapped, "uses_district_set"));
    classes.extend(looked_for(uncapped, "is_planet_class"));
    let ours = our_classes(&source, "UNCAPPED_GENERATORS");
    found.sets("UNCAPPED_GENERATORS", &ours, &classes);

    let habitats = looked_for("planet_is_habitat_equivalent", "uses_district_set");
    let ours = our_classes(&source, "HABITATS");
    found.sets("HABITATS", &ours, &with_district_set(&habitats));
    found.none();
}
