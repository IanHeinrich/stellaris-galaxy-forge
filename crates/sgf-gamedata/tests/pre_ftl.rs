//! What the game's scripts bring with a pre-FTL age and leave of a civilisation that destroys
//! itself, replayed from a throwaway install written in the base game's shape on the sample
//! saves' civilisations, and from the installed game.

use sgf_core::ops::{EmpireFlag, Op, PreFtlAgeStart, PreFtlGovernment, PreFtlRemains, TombWorld};
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::empires::pre_ftl::PreFtlEdit;

use crate::common;
use common::{open_4_5, open_4_5_edited};

/// Of the 4.5 sample: a hive mind in the Stone Age, a country in the Atomic Age, and one on a
/// segment of a shattered ring.
const HIVE: u32 = 36;
const ATOMIC: u32 = 37;
const RING: u32 = 42;

const EFFECTS: &str = r#"
remove_ages = {
	remove_country_flag = stone_age
	remove_country_flag = atomic_age
	remove_country_flag = early_space_age
	remove_country_flag = coal_age
}
settle = {
	if = {
		limit = { owner = { is_gestalt = no } }
		add_building = building_farm
	}
}
set_pre_ftl_age_effect = {
	hidden_effect = {
		remove_ages = yes
		set_pre_ftl_age = $PRE_FTL_AGE$
		set_country_flag = $PRE_FTL_AGE$
		set_country_flag = recently_advanced
		capital_scope = { remove_all_buildings = yes }
		start_situation = { type = pre_ftl_tech_progress_situation }
		if = {
			limit = { is_gestalt = no }
			switch = {
				trigger = has_country_flag
				stone_age = {
					change_government = {
						authority = random
						civics = { civic = civic_fire civic = civic_wheel }
					}
					change_country_flag = {
						icon = { category = "pre_ftl" file = "stone.dds" }
						background= { category = "backgrounds" file = "dawn.dds" }
						colors={ "turquoise" "green" "null" "null" }
					}
					capital_scope = { settle = yes }
				}
				coal_age = {
					change_government = {
						authority = auth_coal
						civics = { civic = civic_coal }
					}
					add_modifier = { modifier = sooty }
					if = {
						limit = { has_technology = tech_coal }
						capital_scope = { add_deposit = d_maybe }
					}
				}
			}
		}
		else = {
			switch = {
				trigger = has_country_flag
				coal_age = {
					change_government = { civics = { civic = civic_hive_coal } }
					capital_scope = {
						add_deposit = d_burrows
						add_deposit = d_failing
					}
				}
			}
		}
	}
}
nuke_pre_ftls_effect = {
	destroy_colony = yes
	set_carrier_flag = nuked_themselves
	if = {
		limit = { is_artificial = no }
		change_pc = pc_ash
		reroll_planet = yes
		remove_all_buildings = yes
		add_deposit = d_boneyard
		set_planet_flag = no_anomalies
	}
}
"#;

/// Among the types a country can have the heaviest is its own, and the first of two that weigh
/// the same.
const GOVERNMENTS: &str = r#"
gov_players = { possible = { has_valid_civic = civic_fire is_ai = no } weight = { base = @heavy } }
gov_light = { possible = { is_ai = yes has_valid_civic = civic_fire } weight = { base = 5 } }
gov_of_fire_and_ice = { possible = { has_valid_civic = civic_fire has_valid_civic = civic_ice } weight = { base = @heavy } }
gov_tribe = {
	possible = { is_ai = yes has_valid_civic = civic_fire has_valid_civic = civic_wheel }
	weight = { base = 10 modifier = { factor = 2 has_valid_civic = civic_wheel } }
}
gov_later = { possible = { is_ai = yes has_valid_civic = civic_fire } weight = { base = 20 } }
gov_coal = { possible = { has_valid_civic = civic_coal } weight = { base = 20 } }
gov_coal_barons = { possible = { has_valid_civic = civic_coal has_technology = tech_coal } weight = { base = 21 } }
gov_wheel_barons = { possible = { has_valid_civic = civic_wheel has_technology = tech_coal } weight = { base = 19 } }
"#;

const CIVICS: &str = "civic_fire = { }\ncivic_wheel = { }\ncivic_ice = { }\ncivic_coal = { }\ncivic_hive_coal = { }\n";

fn install() -> (tempfile::TempDir, GameData) {
    common::hand_written(&[
        (
            "localisation/english/ages_l_english.yml",
            "\u{feff}l_english:\n stone_age:0 \"Stone Age\"\n",
        ),
        ("common/scripted_effects/00_effects.txt", EFFECTS),
        (
            "common/scripted_triggers/00_triggers.txt",
            "is_gestalt = { has_ethic = ethic_gestalt_consciousness }\n",
        ),
        ("common/governments/00_governments.txt", GOVERNMENTS),
        ("common/governments/civics/00_civics.txt", CIVICS),
        (
            "common/scripted_variables/00_variables.txt",
            "@heavy = 100\n",
        ),
        (
            "common/planet_classes/00_classes.txt",
            "pc_ash = { }\npc_ocean = { }\npc_shattered_ring_habitable = { is_artificial_planet = yes }\n",
        ),
    ])
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|&name| name.to_owned()).collect()
}

fn age(gd: &GameData, s: &Session, country: u32, age: &str) -> (PreFtlAgeStart, Vec<String>) {
    let PreFtlEdit { op, left_out } = gd.set_pre_ftl_age(s, country, age);
    match op {
        Op::SetPreFtlAge { start, .. } => (start, left_out),
        op => panic!("{op:?}"),
    }
}

fn tomb_world(gd: &GameData, s: &Session, country: u32) -> (TombWorld, Vec<String>) {
    let PreFtlEdit { op, left_out } = gd.delete_pre_ftl(s, country, true);
    match op {
        Op::DeletePreFtl {
            leave: PreFtlRemains::TombWorld(world),
            ..
        } => (world, left_out),
        op => panic!("{op:?}"),
    }
}

const CLEARED: [&str; 4] = ["stone_age", "atomic_age", "early_space_age", "coal_age"];

#[test]
fn an_age_brings_its_government_flag_and_the_type_its_civics_ask_for() {
    let (_dir, gd) = install();
    let s = open_4_5();
    let edit = gd.set_pre_ftl_age(&s, ATOMIC, "stone_age");
    assert_eq!(edit.left_out, Vec::<String>::new());
    let start = PreFtlAgeStart {
        cleared_flags: names(&CLEARED),
        flags: names(&["recently_advanced"]),
        government: Some(PreFtlGovernment {
            kind: Some("gov_tribe".to_owned()),
            authority: None,
            civics: names(&["civic_fire", "civic_wheel"]),
        }),
        flag: Some(EmpireFlag {
            icon_category: "pre_ftl".to_owned(),
            icon_file: "stone.dds".to_owned(),
            background: "dawn.dds".to_owned(),
            primary: "turquoise".to_owned(),
            secondary: "green".to_owned(),
        }),
        deposits: Vec::new(),
    };
    let op = Op::SetPreFtlAge {
        country: ATOMIC,
        age: "stone_age".to_owned(),
        name: Some("Stone Age".to_owned()),
        start,
    };
    assert_eq!(edit.op, op);
}

/// A gestalt takes the other branch, with deposits, and civics that fit no type keep the
/// country's, which is said.
#[test]
fn a_hive_mind_takes_its_own_branch() {
    let (_dir, gd) = install();
    let (start, left_out) = age(&gd, &open_4_5(), HIVE, "coal_age");
    assert_eq!(
        left_out,
        ["a new government type: civic_hive_coal fit none"]
    );
    assert_eq!(start.deposits, ["d_burrows", "d_failing"]);
    let government = start.government.expect("a government");
    assert_eq!((government.kind, government.authority), (None, None));
    assert_eq!(government.civics, ["civic_hive_coal"]);
}

/// What an age does that the op cannot write, or does only behind a condition it cannot judge,
/// is said, but for buildings. So is the type, when one it cannot judge outweighs those it can.
#[test]
fn what_the_op_cannot_write_is_said() {
    let (_dir, gd) = install();
    let (start, left_out) = age(&gd, &open_4_5(), ATOMIC, "coal_age");
    let government = start.government.expect("a government");
    assert_eq!(government.authority.as_deref(), Some("auth_coal"));
    assert_eq!(government.kind, None);
    assert_eq!(start.deposits, Vec::<String>::new());
    assert_eq!(
        left_out,
        [
            "add_modifier",
            "add_deposit d_maybe behind a condition",
            "a new government type: gov_coal_barons may fit civic_coal",
        ]
    );
}

/// A civilisation without the situation that moves it on takes the age and stays there.
#[test]
fn a_civilisation_that_does_not_progress_is_said() {
    let (_dir, gd) = install();
    let s = open_4_5_edited(|gamestate| {
        *gamestate = gamestate.replace("pre_ftl_tech_progress_situation", "another_situation");
    });
    let (start, left_out) = age(&gd, &s, ATOMIC, "stone_age");
    assert_eq!(start, age(&gd, &open_4_5(), ATOMIC, "stone_age").0);
    assert_eq!(
        left_out,
        [
            "start_situation pre_ftl_tech_progress_situation: the country has none, so it stays \
             at stone_age"
        ]
    );
}

/// An age no branch names still clears the others' flags; the country's old flag picks nothing.
#[test]
fn an_age_the_scripts_do_not_know_brings_its_flags_alone() {
    let (_dir, gd) = install();
    let edit = gd.set_pre_ftl_age(&open_4_5(), ATOMIC, "diesel_age");
    let Op::SetPreFtlAge { name, start, .. } = &edit.op else {
        panic!("{:?}", edit.op);
    };
    assert_eq!(*name, None);
    let flags = PreFtlAgeStart {
        cleared_flags: names(&CLEARED),
        flags: names(&["recently_advanced"]),
        ..PreFtlAgeStart::default()
    };
    assert_eq!(*start, flags);
    assert_eq!(
        edit.left_out,
        ["set_pre_ftl_age_effect gives no government or flag for diesel_age"]
    );
    let mut session = open_4_5();
    session.apply(edit.op).expect("the op");

    let (_dir, bare) = common::hand_written(&[("common/scripted_effects/00_effects.txt", "")]);
    let (start, left_out) = age(&bare, &open_4_5(), ATOMIC, "stone_age");
    assert_eq!(start, PreFtlAgeStart::default());
    assert_eq!(
        left_out[0],
        "set_pre_ftl_age_effect, which the playset does not define"
    );
}

#[test]
fn a_tomb_world_is_what_the_nuke_leaves_of_a_natural_planet() {
    let (_dir, gd) = install();
    let s = open_4_5();
    let (world, left_out) = tomb_world(&gd, &s, ATOMIC);
    assert_eq!(left_out, Vec::<String>::new());
    assert_eq!(world.class.expect("a class").class, "pc_ash");
    assert_eq!(world.deposits, ["d_boneyard"]);
    assert_eq!(world.flags, ["nuked_themselves", "no_anomalies"]);
    let (world, _) = tomb_world(&gd, &s, RING);
    assert_eq!(
        world,
        TombWorld {
            flags: names(&["nuked_themselves"]),
            ..TombWorld::default()
        }
    );
    let planet = gd.delete_pre_ftl(&s, ATOMIC, false).op;
    let leave = PreFtlRemains::Planet;
    let country = ATOMIC;
    assert_eq!(planet, Op::DeletePreFtl { country, leave });
}

/// The installed game's ten ages, each read whole for a country and a hive mind, and applied.
#[test]
fn the_installed_games_scripts_are_read_whole() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let s = open_4_5();
    let blocked = ["machine_age", "atomic_age", "early_space_age"];
    for (age, kind) in [
        ("stone_age", "gov_tribal_society"),
        ("bronze_age", "gov_tribal_society"),
        ("iron_age", "gov_feudal_realms"),
        ("late_medieval_age", "gov_feudal_realms"),
        ("renaissance_age", "gov_feudal_realms"),
        ("steam_age", "gov_feudal_realms"),
        ("industrial_age", "gov_fragmented_nation_states"),
        ("machine_age", "gov_fragmented_nation_states"),
        ("atomic_age", "gov_fragmented_nation_states"),
        ("early_space_age", "gov_fragmented_nation_states"),
    ] {
        for (country, kind) in [(ATOMIC, Some(kind)), (HIVE, Some("gov_hive_mind"))] {
            let edit = gd.set_pre_ftl_age(&s, country, age);
            assert_eq!(edit.left_out, Vec::<String>::new(), "{country} {age}");
            let Op::SetPreFtlAge { name, start, .. } = &edit.op else {
                panic!("{:?}", edit.op);
            };
            assert!(name.is_some() && start.flag.is_some(), "{country} {age}");
            assert!(start.cleared_flags.len() >= 10, "{country} {age}");
            let government = start.government.as_ref().expect("a government");
            assert_eq!(government.kind.as_deref(), kind, "{country} {age}");
            assert_eq!(government.civics.len(), 2, "{country} {age}");
            let deposits = if blocked.contains(&age) { 2 } else { 0 };
            assert_eq!(start.deposits.len(), deposits, "{country} {age}");
            let held = s.graph().countries.iter().find(|c| c.id == country);
            if held.expect("the country").preftl_age.as_deref() != Some(age) {
                let mut session = s.clone();
                session.apply(edit.op).expect("the op");
            }
        }
    }
    let (world, left_out) = tomb_world(gd, &s, ATOMIC);
    assert_eq!(left_out, Vec::<String>::new());
    assert_eq!(world.class.expect("a class").class, "pc_nuked");
    assert_eq!(world.deposits, ["d_metal_boneyard"]);
    assert_eq!(world.flags.len(), 2);
}

const AGES: &str = "common/technology_ages/preftl/preftl_ages.txt";

/// A mod's age stands where its `next_age` puts it, not where its file does, and one no age leads
/// to is still listed.
#[test]
fn the_ages_are_listed_in_the_order_each_leads_to_the_next() {
    let base = "# The ages.\nbronze_age = {\n\tnext_age = iron_age\n}\nstone_age = {\n\tnext_age = bronze_age\n}\niron_age = {\n}\n";
    let (_dir, gd) = common::hand_written(&[(AGES, base)]);
    assert_eq!(
        gd.pre_ftl_age_keys(),
        ["stone_age", "bronze_age", "iron_age"]
    );

    let copper = "copper_age = {\n\tnext_age = bronze_age\n}\nstone_age = {\n\tnext_age = copper_age\n}\nloop_age = {\n\tnext_age = loop_age\n}\nlost_age = {\n\tnext_age = no_such_age\n}\n";
    let (_dir, gd) = common::hand_written_with_mods(
        &[(AGES, base)],
        &[(
            "copper",
            &[("common/technology_ages/preftl/z_copper.txt", copper)],
        )],
    );
    assert_eq!(
        gd.pre_ftl_age_keys(),
        [
            "stone_age",
            "copper_age",
            "bronze_age",
            "iron_age",
            "lost_age",
            "loop_age"
        ]
    );
}

/// A mod's age that joins the chain partway, with no age leading to it, stands before the one it
/// leads to.
#[test]
fn an_age_joining_the_chain_partway_stands_before_the_age_it_leads_to() {
    let ages = "stone_age = {\n\tnext_age = bronze_age\n}\nbronze_age = {\n\tnext_age = iron_age\n}\niron_age = {\n}\ncopper_age = {\n\tnext_age = bronze_age\n}\n";
    let (_dir, gd) = common::hand_written(&[(AGES, ages)]);
    assert_eq!(
        gd.pre_ftl_age_keys(),
        ["stone_age", "copper_age", "bronze_age", "iron_age"]
    );
}

#[test]
fn the_installed_game_has_ten_ages_from_stone_to_early_space() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    assert_eq!(
        gd.pre_ftl_age_keys(),
        [
            "stone_age",
            "bronze_age",
            "iron_age",
            "late_medieval_age",
            "renaissance_age",
            "steam_age",
            "industrial_age",
            "machine_age",
            "atomic_age",
            "early_space_age"
        ]
    );
}
