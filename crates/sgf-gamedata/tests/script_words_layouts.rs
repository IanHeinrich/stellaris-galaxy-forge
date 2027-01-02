//! What a system's layout states and spawns through each word that fires an event, sets a flag or
//! leaves an effect to chance.

use sgf_gamedata::GameData;
use sgf_gamedata::construction::layout::{Plan, lay_out};
use sgf_gamedata::generate::body_effects::LeftOut;
use sgf_gamedata::generate::layouts::{Eligibility, Unsupported};
use sgf_gamedata::scripts::chain::{self, Chain};

use crate::common;
use crate::common::layouts::{self, FILES};
use crate::script_words::COMMON;

const LAYOUTS: &str = "common/solar_system_initializers/00_fx.txt";

/// An install whose one layout, `fx_layout`, has a planet whose `init_effect` runs `body`, and
/// runs `system` itself.
fn layout(body: &str, system: &str) -> (tempfile::TempDir, GameData) {
    let text = format!(
        "fx_layout = {{
	class = rl_single
	usage = misc_system_init
	usage_odds = 5
	planet = {{ count = 1 class = star orbit_distance = 0 }}
	change_orbit = 40
	planet = {{ count = 1 class = pc_rock orbit_distance = 20 init_effect = {{ {body} }} }}
	init_effect = {{ {system} }}
}}
"
    );
    let files: Vec<(&str, &str)> = FILES
        .iter()
        .map(|&(rel, held)| (rel, if rel == LAYOUTS { &text } else { held }))
        .collect();
    common::hand_written(&files)
}

#[test]
fn a_layouts_carrier_flag_is_stated_of_its_body() {
    let (_dir, gd) = layout(
        "set_carrier_flag = fx_carried
		if = { limit = { always = yes } set_carrier_flag = fx_maybe }",
        "",
    );
    let init = gd.initializers.get("fx_layout").expect("fx_layout");
    let stated = &init.planets[1].stated;
    assert_eq!(stated.flags, ["fx_carried"]);
    let unread: Vec<(&str, u32)> = stated
        .script
        .iter()
        .map(|raw| (raw.key.as_str(), raw.modelled))
        .collect();
    assert_eq!(unread, [("if", 1)], "the flag behind the check is counted");
}

#[test]
fn a_layout_may_fire_any_event_and_leave_to_chance_what_a_new_system_is_built_without() {
    for kind in [
        "country_event",
        "carrier_event",
        "system_event",
        "starbase_event",
    ] {
        let fires = format!("{kind} = {{ id = fx.1 }}");
        for (body, system) in [(fires.as_str(), ""), ("", fires.as_str())] {
            let (_dir, gd) = layout(body, system);
            assert_eq!(
                layouts::of(&gd, "fx_layout"),
                Eligibility::Special,
                "{kind}, in the body: {}",
                system.is_empty()
            );
        }
    }
    for (chance, effect) in [
        ("random_list = { 50 = {", "} }"),
        ("locked_random_list = { 50 = {", "} }"),
        ("random = { chance = 50", "}"),
    ] {
        let (_dir, gd) = layout(&format!("{chance} set_carrier_flag = fx {effect}"), "");
        assert_eq!(
            layouts::of(&gd, "fx_layout"),
            Eligibility::Special,
            "{chance}"
        );
        let (_dir, gd) = layout(&format!("{chance} fx_unknown = yes {effect}"), "");
        assert_eq!(
            layouts::of(&gd, "fx_layout"),
            Eligibility::Unsupported(Unsupported::Effect("fx_unknown".to_owned())),
            "{chance}"
        );
    }
}

/// A counted `while` is built turn by turn, so what it plants is not also left out.
#[test]
fn what_a_counted_loop_plants_is_not_left_out() {
    let plants = "create_archaeological_site = fx_site add_anomaly = { category = fx_find }";
    for (block, out) in [
        ("while = { count = 2", Vec::new()),
        (
            "random_list = { 50 =",
            vec![LeftOut::DigSite, LeftOut::Anomaly],
        ),
    ] {
        let body = match block.ends_with('=') {
            true => format!("{block} {{ {plants} }} }}"),
            false => format!("{block} {plants} }}"),
        };
        let (_dir, gd) = layout(&body, "");
        let init = gd.initializers.get("fx_layout").expect("fx_layout");
        assert_eq!(init.planets[1].left_out, out, "{block}");
    }
}

/// The chain of `fx_layout`, whose planet runs `body` and whose own effects are `system`.
fn chained(body: &str, system: &str) -> Chain {
    let (_dir, gd) = layout(body, system);
    chain::walk(&gd.scripts, &gd.initializers, "fx_layout")
}

#[test]
fn a_layouts_chain_reads_every_word_that_sets_a_planet_flag() {
    for set in [
        "set_planet_flag = fx_set",
        "set_carrier_flag = fx_set",
        "set_timed_planet_flag = { flag = fx_set days = 30 }",
        "set_timed_carrier_flag = { flag = fx_set days = 30 }",
    ] {
        assert_eq!(chained(set, "").planet_flags, ["fx_set"], "{set}");
    }
}

/// `effect` in each block that runs it by chance and keeps the scope it stands in.
fn by_chance(effect: &str) -> [String; 3] {
    [
        format!("random_list = {{ 50 = {{ {effect} }} }}"),
        format!("locked_random_list = {{ 50 = {{ {effect} }} }}"),
        format!("random = {{ chance = 50 {effect} }}"),
    ]
}

#[test]
fn a_target_saved_by_chance_names_the_layouts_system() {
    for effects in by_chance("save_event_target_as = fx_here") {
        assert_eq!(
            chained("", &effects).system_targets,
            ["fx_here"],
            "{effects}"
        );
    }
}

#[test]
fn a_wormhole_spawned_by_chance_stands_in_the_layouts_system() {
    for effects in by_chance("spawn_natural_wormhole = { bypass_type = wormhole }") {
        let (_dir, gd) = layout("", &effects);
        let init = gd.initializers.get("fx_layout").expect("fx_layout");
        assert_eq!(init.bypasses.own.len(), 1, "{effects}");
    }
}

#[test]
fn a_structure_spawned_by_chance_stands_in_the_layouts_system() {
    for effects in by_chance("spawn_megastructure = { type = fx_gate }") {
        let (_dir, gd) = layout("", &effects);
        let init = gd.initializers.get("fx_layout").expect("fx_layout");
        let rows: Vec<(&str, bool)> = init
            .megastructures
            .iter()
            .map(|row| (row.kind.as_str(), row.always))
            .collect();
        assert_eq!(rows, [("fx_gate", false)], "{effects}");
    }
}

#[test]
fn a_day_one_claim_and_spawn_by_chance_stay_on_the_system_looped_over() {
    let effect = "spawn_natural_wormhole = { bypass_type = wormhole } \
        create_starbase = { owner = event_target:fx_owner size = starbase_outpost }";
    for effects in by_chance(effect) {
        let event = format!(
            "namespace = fx
event = {{
	id = fx.1
	immediate = {{ every_system = {{ limit = {{ has_star_flag = fx_star }} {effects} }} }}
}}
"
        );
        let (_dir, gd) = common::hand_written(&[
            COMMON,
            (
                "common/on_actions/00_fx.txt",
                "on_game_start = {\n\tevents = { fx.1 }\n}\n",
            ),
            ("events/fx.txt", &event),
        ]);
        let claims = gd.scripts.claims();
        let owned: Vec<&[String]> = claims
            .all()
            .iter()
            .map(|claim| &claim.required_flags[..])
            .collect();
        assert_eq!(owned, [["fx_star".to_owned()]], "{effects}");
        let spawned: Vec<(&[String], bool)> = claims
            .placements()
            .all()
            .iter()
            .map(|placed| (&placed.required_flags[..], placed.sited))
            .collect();
        assert_eq!(spawned, [(&["fx_star".to_owned()][..], true)], "{effects}");
    }
}

#[test]
fn a_spawned_planet_loses_the_flags_removed_by_either_word() {
    for word in ["remove_planet_flag", "remove_carrier_flag"] {
        let stage = format!(
            "fx_core = {{
	on_build_complete = {{
		spawn_planet = {{
			class = pc_rock
			location = fromfrom.planet
			orbit_location = yes
			orbit_distance_offset = 5
			size = 10
			init_effect = {{ set_planet_flag = fx_gone set_carrier_flag = fx_kept {word} = fx_gone }}
		}}
	}}
}}
"
        );
        let (_dir, gd) = common::hand_written(&[("common/megastructures/fx.txt", &stage)]);
        let laid = lay_out(&gd, "fx_core", &Plan::default()).expect("fx_core");
        let [planet] = &laid.planets[..] else {
            panic!("{word}: {laid:?}");
        };
        let flags: Vec<String> = planet
            .flags
            .iter()
            .map(|flag| format!("{flag:?}"))
            .collect();
        assert_eq!(flags.len(), 1, "{word}: {flags:?}");
        assert!(flags[0].contains("fx_kept"), "{word}: {flags:?}");
        assert_eq!(planet.unfollowed, Vec::<String>::new(), "{word}");
    }
}
