//! What the technologies window says can give a technology the game never deals: read from a
//! throwaway install with a mod, then from the real Stellaris install, when this machine has one.

use std::collections::BTreeMap;

use sgf_gamedata::GameData;
use sgf_gamedata::empires::technology_givers::{GiftSort, GiverKind};
use sgf_gamedata::views::{GiverView, TechnologyView};

use crate::common::{self, INSTALL, PLAYSET};

const LOC: &str = "\u{feff}l_english:
 ap_hunt:0 \"Dragon Hunt\"
 ap_hunt_desc:0 \"Slay one.\"
 HUNT_PROJECT:0 \"Track the Dragon\"
 hunt.1.name:0 \"The Hunt Begins\"
 hunt.2.name:0 \"Dragon Slain\"
 wreck.1.name:0 \"A Strange Wreck\"
 wreck.1.desc:0 \"Something drifts here.\"
 stray.1.name:0 \"The Stray\"
 guest.1.name:0 \"[From.GetName] Arrives\"
 raid.1.name:0 \"Raiders\"
 r_cup:0 \"The Cup\"
 site_ruin:0 \"Old Ruin\"
 origin_smiths:0 \"Smiths\"
 tr_lore:0 \"Dragon Lore\"
";

const EVENTS: &str = "namespace = hunt
country_event = { id = hunt.1 title = hunt.1.name is_triggered_only = yes
	immediate = { enable_special_project = { name = \"HUNT_PROJECT\" location = root } } }
country_event = { id = hunt.2 title = \"hunt.2.name\" is_triggered_only = yes
	option = { name = OK give_technology = { tech = tech_scales message = no } } }
ship_event = { id = wreck.1 title = { text = wreck.1.name trigger = { always = yes } } desc = wreck.1.desc
	option = { owner = { study = { TECH = tech_scales HOW = 0.25 } } } }
country_event = { id = guest.1 title = guest.1.name
	option = { add_research_option = tech_gate } }
country_event = { id = raid.1 title = raid.1.name
	immediate = {
		create_country = { name = x type = pirate effect = { give_technology = { tech = tech_gate } } }
		last_created_country = { save_global_event_target_as = raiders }
		event_target:raiders = { add_research_option = tech_gate }
	} }
country_event = { id = quiet.1 hide_window = yes title = stray.1.name
	immediate = {
		if = { limit = { has_origin = origin_smiths } give_technology = { tech = tech_forge } }
		if = { limit = { NOT = { has_origin = origin_smiths } } add_research_option = tech_gate }
		every_playable_country = { limit = { has_origin = origin_smiths } add_research_option = tech_anvil }
	} }
country_event = { id = quiet.2 hide_window = yes immediate = { inline_script = { script = give WHAT = tech_cup } } }
country_event = { id = stray.1 title = stray.1.name option = { country_event = { id = quiet.2 days = 3 } } }
ship_event = { id = ruin.1 hide_window = yes immediate = { add_research_option = tech_ruin } }
";

const TECHNOLOGIES: &str = "
tech_scales = { area = physics tier = 1 weight = 0 }
tech_gate = { area = physics tier = 1 weight = 0 }
tech_forge = { area = physics tier = 1 weight = 0 }
tech_anvil = { area = physics tier = 1 weight = 0 }
tech_cup = { area = physics tier = 1 weight = 0 }
tech_ruin = { area = physics tier = 1 weight = 0 }
tech_dealt = { area = physics tier = 1 weight = 5 }
";

fn install() -> (tempfile::TempDir, GameData) {
    common::hand_written_with_mods(
        &[
            ("localisation/english/t_l_english.yml", LOC),
            ("common/technology/a.txt", TECHNOLOGIES),
            ("events/a.txt", EVENTS),
            (
                "common/scripted_effects/a.txt",
                "study = { if = { limit = { always = yes } add_tech_progress = { tech = $TECH$ progress = $HOW$ } } }",
            ),
            (
                "common/inline_scripts/give.txt",
                "add_research_option = $WHAT$",
            ),
            (
                "common/ascension_perks/a.txt",
                "ap_hunt = { on_enabled = { hidden_effect = { country_event = { id = hunt.1 } } } }",
            ),
            (
                "common/special_projects/a.txt",
                "special_project = { key = \"HUNT_PROJECT\" on_success = { country_event = { id = hunt.2 } } }",
            ),
            (
                "common/relics/a.txt",
                "r_cup = { active_effect = { add_research_option = tech_cup give_technology = { tech = tech_dealt } } }",
            ),
            (
                "common/archaeological_site_types/a.txt",
                "site_ruin = { stage = { difficulty = 1 event = ruin.1 } }",
            ),
            (
                "common/governments/civics/a.txt",
                "origin_smiths = { is_origin = yes }",
            ),
            (
                "common/on_actions/a.txt",
                "on_game_start = { events = { quiet.1 } }",
            ),
        ],
        &[(
            "lore",
            &[(
                "common/traditions/lore.txt",
                "tr_lore = { on_enabled = { add_research_option = tech_scales } }",
            )],
        )],
    )
}

fn of<'a>(all: &'a [TechnologyView], key: &str) -> &'a TechnologyView {
    all.iter().find(|each| each.key == key).expect("defined")
}

fn named(each: &TechnologyView) -> Vec<(&str, GiverKind, GiftSort)> {
    (each.givers.iter())
        .map(|giver| (&giver.name[..], giver.kind, giver.gives))
        .collect()
}

#[test]
fn a_special_unlock_names_what_gives_it_as_a_player_knows_it() {
    use GiftSort::{Option, Progress, Researched};
    let (_dir, gd) = install();
    let all = gd.technology_views();
    // The perk starts the project, whose event gives it; the mod's tradition counts as the
    // game's own would.
    let scales = of(&all, "tech_scales");
    assert_eq!(
        named(scales),
        [
            ("Dragon Hunt", GiverKind::AscensionPerk, Researched),
            ("Dragon Lore", GiverKind::Tradition, Option),
            ("A Strange Wreck", GiverKind::Event, Progress),
        ]
    );
    let said: Vec<_> = (scales.givers.iter())
        .map(|giver| giver.description.as_deref())
        .collect();
    assert_eq!(
        said,
        [Some("Slay one."), None, Some("Something drifts here.")]
    );
    // An event with no window is known by the one that leads to it.
    assert_eq!(
        named(of(&all, "tech_cup")),
        [
            ("The Cup", GiverKind::Relic, Option),
            ("The Stray", GiverKind::Event, Option)
        ]
    );
    assert_eq!(
        named(of(&all, "tech_ruin")),
        [("Old Ruin", GiverKind::ArchaeologicalSite, Option)]
    );
    assert_eq!(
        named(of(&all, "tech_forge")),
        [("Smiths", GiverKind::Origin, Researched)]
    );
    assert_eq!(
        named(of(&all, "tech_anvil")),
        [("Smiths", GiverKind::Origin, Option)]
    );
}

#[test]
fn a_giver_without_a_name_or_for_another_country_is_left_out() {
    let (_dir, gd) = install();
    let all = gd.technology_views();
    assert_eq!(named(of(&all, "tech_gate")), []);
    assert_eq!(named(of(&all, "tech_dealt")), []);
}

/// Cases read from the files of 4.6: what the game gives each of them with.
#[test]
fn the_special_unlocks_of_the_game_name_what_gives_them() {
    use GiverKind::*;
    let Some(gd) = INSTALL.as_ref() else { return };
    let started = std::time::Instant::now();
    let all = gd.technology_views();
    let took = started.elapsed();
    let special: Vec<&TechnologyView> = (all.iter())
        .filter(|each| !each.givers.is_empty() || never_dealt(gd, &each.key))
        .collect();
    let known = (special.iter().filter(|each| !each.givers.is_empty())).count();
    let mut kinds: BTreeMap<GiverKind, usize> = BTreeMap::new();
    for each in &special {
        eprintln!(
            "{} | {} | {:?} +{}",
            each.key,
            each.name,
            named(each),
            each.more_givers
        );
        let mut of: Vec<GiverKind> = each.givers.iter().map(|giver| giver.kind).collect();
        of.sort();
        of.dedup();
        for kind in of {
            *kinds.entry(kind).or_default() += 1;
        }
    }
    eprintln!("{known} of {}, {kinds:?}, in {took:?}", special.len());
    let gives = |key: &str, name: &str, kind: GiverKind| {
        let has = |giver: &GiverView| giver.name == name && giver.kind == kind;
        assert!(of(&all, key).givers.iter().any(has), "{key}: {name}");
    };
    gives("tech_colossus", "Colossus Project", AscensionPerk);
    gives("tech_dragon_armor", "Voidworm Plague", Situation);
    gives(
        "tech_secrets_cybrex",
        "Secrets of the Cybrex",
        ArtifactAction,
    );
    gives("tech_orbital_arc_furnace", "Arc Welders", Origin);
    gives("tech_cryovault", "Absolute Zero", ArchaeologicalSite);
    gives("tech_neuroregeneration", "Mysterious Tanker", Anomaly);
    let colossus = of(&all, "tech_colossus");
    assert_eq!(colossus.givers.len(), 1, "{:?}", named(colossus));
    assert_eq!(colossus.givers[0].gives, GiftSort::Researched);
    // Those left are mostly what every empire starts with, and the arms of space creatures.
    assert!(known * 100 >= special.len() * 65, "{known}");
    let givers = || all.iter().flat_map(|each| &each.givers);
    assert!(givers().all(|giver| giver.icon.is_some()));
    assert!(givers().all(|giver| !giver.name.contains(['$', '[', '_'])));
}

fn never_dealt(gd: &GameData, key: &str) -> bool {
    (gd.empires.technologies.iter()).any(|def| def.key == key && def.weight.is_none())
}

#[test]
fn the_special_unlocks_of_the_enabled_mods_read() {
    let Some(gd) = PLAYSET.as_ref() else { return };
    let started = std::time::Instant::now();
    let all = gd.technology_views();
    let took = started.elapsed();
    let special = (all.iter()).filter(|each| never_dealt(gd, &each.key) && each.source.is_some());
    let (known, unknown): (Vec<_>, Vec<_>) = special.partition(|each| !each.givers.is_empty());
    eprintln!(
        "{} known and {} unknown from mods, in {took:?}",
        known.len(),
        unknown.len()
    );
    for each in known {
        eprintln!("{} | {} | {:?}", each.key, each.name, named(each));
    }
    let mut names = all.iter().flat_map(|each| &each.givers);
    assert!(names.all(|giver| !giver.name.contains(['$', '['])));
}
