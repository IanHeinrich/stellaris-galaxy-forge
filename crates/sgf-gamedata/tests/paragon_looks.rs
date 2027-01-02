//! The paragons whose species or portrait the scripts leave to the game: one of several classes,
//! and one of the species a fallen empire has.

use std::collections::BTreeSet;

use sgf_core::entity::get_target_species;
use sgf_core::ops::{NewParagon, Op};
use sgf_core::session::Session;
use sgf_core::views::leader_roster::ParagonSpecies;
use sgf_gamedata::empires::paragons::{ParagonChoice, ParagonOffer, ParagonRefusal, ParagonState};
use sgf_gamedata::{Diagnostic, GameData};

use crate::common;
use crate::paragons::{added, only, refusal, species};

const PLAYER: u32 = 0;
/// The target the 4.5 and 4.6 samples name a fallen empire's species by.
const FALLEN: &str = "fallen_4_species";

const CLASSES: &str = "AAA = { archetype = BIOLOGICAL randomized = no }
BBB = { archetype = BIOLOGICAL randomized = no }
BARE = { archetype = BIOLOGICAL }
NOR = { archetype = BIOLOGICAL }
";

/// `BARE` has portraits only on paper: one is not in the install and one is a flat picture.
const SETS: &str = "aaa = {
	species_class = AAA
	portraits = { \"a_group\" \"a_rat\" }
	non_randomized_portraits = { \"a_rat\" }
	conditional_portraits = { randomizable = { host_has_dlc = \"More\" } portraits = { \"a_dlc\" } }
}
bbb = {
	species_class = BBB
	conditional_portraits = { randomizable = { host_has_dlc = \"More\" } portraits = { \"b_dlc\" } }
	conditional_portraits = { randomizable = no portraits = { \"b_never\" } }
}
bare = { species_class = BARE portraits = { \"missing\" \"flat\" } }
nor = { species_class = NOR portraits = { \"nor1\" } }
";

const PORTRAITS: &str = "portraits = {
	a_f = { entity = \"e\" }
	a_m = { entity = \"e\" }
	a_rat = { entity = \"e\" }
	a_dlc = { entity = \"e\" }
	b_dlc = { entity = \"e\" }
	b_never = { entity = \"e\" }
	nor1 = { entity = \"e\" }
	flat = { texturefile = \"flat.dds\" }
}
portrait_groups = {
	a_group = {
		default = a_m
		game_setup = { add = { portraits = { a_f a_m } } }
		species = { add = { portraits = { a_f a_m } } }
		pop = { add = { portraits = { a_f a_m } } }
		leader = {
			add = { trigger = { gender = female } portraits = { a_f } }
			add = { trigger = { gender = male } portraits = { a_m } }
		}
		ruler = { add = { portraits = { a_f a_m } } }
	}
}
";

const LEADER: &str = "create_leader = {
		class = commander
		tier = tier_known
		species = event_target:hers
		name = ada
		custom_description = ada_desc
		gender = female
		set_age = 40
		randomize_traits = no
		effect = { save_global_event_target_as = ada }
	}";

const FALLEN_EMPIRE: &str = "fallen_empire_4 = {
	create_country_effect = {
		create_species = {
			class = random_non_machine
			portrait = random
			traits = random
			effect = { save_global_event_target_as = fallen_4_species }
		}
	}
}
";

fn install(makes: &str) -> (tempfile::TempDir, GameData) {
    let event = format!(
        "country_event = {{
	id = fx.1
	immediate = {{ {makes} }}
	option = {{ tag = hire_leader event_target:ada = {{ set_owner = root }} }}
}}
"
    );
    common::hand_written(&[
        ("common/leader_classes/00.txt", "commander = { }\n"),
        ("common/leader_tiers/00.txt", "tier_known = { tier = 2 }\n"),
        ("common/species_classes/00.txt", CLASSES),
        ("common/portrait_sets/00.txt", SETS),
        ("common/fallen_empires/00.txt", FALLEN_EMPIRE),
        ("gfx/portraits/portraits/00.txt", PORTRAITS),
        ("events/fx.txt", &event),
    ])
}

/// Without them no portrait can be rolled, so the player is told why a paragon is refused.
#[test]
fn portrait_sets_that_cannot_be_read_are_told_of() {
    let unreadable = |files: &[(&str, &str)]| -> Vec<(String, String)> {
        let (_dir, gd) = common::hand_written(files);
        (gd.diagnostics.iter())
            .filter_map(|diagnostic| match diagnostic {
                Diagnostic::Unreadable { file, reason } => {
                    let file = file
                        .strip_prefix(&gd.layout.install)
                        .expect("in the install");
                    let file = file.to_string_lossy().replace('\\', "/");
                    Some((file, reason.clone()))
                }
                _ => None,
            })
            .collect()
    };
    let one = |file: &str, reason: &str| vec![(file.to_owned(), reason.to_owned())];
    let classes = ("common/species_classes/00.txt", CLASSES);
    assert_eq!(
        unreadable(&[classes]),
        one("common/portrait_sets", "no portrait sets found")
    );
    let own = "AAA = { portraits = { \"a_rat\" } }\n";
    assert_eq!(
        unreadable(&[("common/species_classes/00.txt", own)]),
        [],
        "the class lists its own"
    );
    let set = "lost = { portraits = { \"a\" } }\n";
    assert_eq!(
        unreadable(&[classes, ("common/portrait_sets/00.txt", set)]),
        one(
            "common/portrait_sets/00.txt",
            "portrait set lost has no species_class"
        )
    );
    assert_eq!(
        unreadable(&[classes, ("common/portrait_sets/00.txt", SETS)]),
        []
    );
}

#[test]
fn the_installs_portrait_sets_all_have_a_class() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let sets = gd.empires.portrait_sets.iter();
    let without = sets.filter(|set| set.species_class.is_none()).count();
    assert_eq!((gd.empires.portrait_sets.is_empty(), without), (false, 0));
}

/// A species of class `class` made for Ada.
fn of(class: &str) -> String {
    format!("create_species = {{ class = {class} effect = {{ save_event_target_as = hers }} }}")
}

/// A random list that makes Ada of each of `classes`, none in an empire of that class.
fn of_classes(classes: &[&str]) -> String {
    let cases: String = classes
        .iter()
        .map(|class| {
            format!(
                "10 = {{
		modifier = {{ factor = 0 owner_main_species = {{ is_species_class = {class} }} }}
		{}
		{LEADER}
	}}
",
                of(class)
            )
        })
        .collect();
    format!("random_list = {{ {cases} }}")
}

fn choice(gd: &GameData, session: &Session, country: u32) -> ParagonChoice {
    let rows = gd.paragon_choices(gd.paragon_views(), session, country);
    let mut rows = rows.expect("the paragons").into_iter();
    rows.find(|row| row.key == "ada").expect("a row")
}

fn paragon(choice: &ParagonChoice) -> &NewParagon {
    match &choice.version.offer {
        ParagonOffer::Add { paragon, .. } => paragon,
        offer => panic!("{offer:?}"),
    }
}

/// Write `value` over what follows `key` up to the end of its line, in row `id` of `species_db`.
fn put(gamestate: &mut String, id: &str, key: &str, value: &str) {
    let row = (gamestate.find(&format!("\n\t{id}=\n\t{{\n"))).expect("a row");
    let key = format!("\n\t\t{key}=");
    let start = row + gamestate[row..].find(&key).expect("its line") + key.len();
    let end = start + gamestate[start..].find('\n').expect("its end");
    gamestate.replace_range(start..end, value);
}

/// The 4.5 sample with the player's species of class `class`.
fn of_class(class: &str) -> Session {
    common::open_4_5_edited(|gamestate| {
        let country = gamestate.find("\ncountry=\n{\n").expect("the countries");
        let founder = "\n\t\tfounder_species_ref=";
        let at = country + gamestate[country..].find(founder).expect("the founder") + founder.len();
        let id = gamestate[at..].lines().next().expect("an id").to_owned();
        put(gamestate, &id, "class", &format!("\"{class}\""));
    })
}

/// The 4.5 sample with the species [`FALLEN`] names of portrait `a_group` and gender `gender`.
fn of_gender(gender: &str) -> Session {
    let id = get_target_species(common::open_4_5().doc(), FALLEN).expect("the species");
    let id = id.id.to_string();
    common::open_4_5_edited(|gamestate| {
        put(gamestate, &id, "portrait", "\"a_group\"");
        put(gamestate, &id, "gender", gender);
    })
}

#[test]
fn one_of_several_classes_is_not_of_the_empires_own() {
    let (_dir, gd) = install(&of_classes(&["AAA", "BBB"]));
    let session = common::open_4_6();
    let row = choice(&gd, &session, PLAYER);
    assert_eq!(row, choice(&gd, &session, PLAYER));
    assert_eq!(row.state, ParagonState::Absent);

    for (own, class, portrait) in [("AAA", "BBB", "b_dlc"), ("BBB", "AAA", "a_f")] {
        let row = choice(&gd, &of_class(own), PLAYER);
        let read = paragon(&row);
        assert_eq!(species(read).class, class);
        assert_eq!(read.portrait, portrait);
        assert_eq!(row.version.portrait.as_deref(), Some(portrait));
        let face = row.face.expect("a face");
        assert!(face.contains(portrait), "{face}");
    }
}

/// A list within a case is part of the same roll, and what rules the case out rules it out.
#[test]
fn a_list_within_a_case_keeps_what_rules_the_case_out() {
    let within = of_classes(&["BBB"]);
    let makes =
        of_classes(&["AAA", "NOR"]).replacen(&format!("{}\n\t\t{LEADER}", of("NOR")), &within, 1);
    assert!(makes.contains(&within));
    let (_dir, gd) = install(&makes);
    // The case for `NOR` holds the one for `BBB`.
    let row = choice(&gd, &of_class("NOR"), PLAYER);
    assert_eq!(species(paragon(&row)).class, "AAA");
    let row = choice(&gd, &of_class("AAA"), PLAYER);
    assert_eq!(species(paragon(&row)).class, "BBB");
}

#[test]
fn a_class_something_other_than_a_roll_decides_is_refused() {
    let (a, b) = (of("AAA"), of("BBB"));
    let two = |first: &str, second: &str| {
        format!("if = {{ limit = {{ is_ai = yes }} {first} }} else = {{ {second} }}")
    };
    let both = of_classes(&["AAA", "BBB"]);
    let guard = "owner_main_species = { is_species_class = BBB }";
    assert!(both.contains(guard));
    let unknown = [
        "owner_main_species = { NOT = { is_species_class = BBB } }",
        "owner_main_species = { is_species_class = BBB has_trait = trait_old }",
        "is_ai = yes",
    ];
    let mut makes = vec![
        ("species", format!("{} {LEADER}", two(&a, &b))),
        (
            "leader",
            two(&format!("{a} {LEADER}"), &format!("{b} {LEADER}")),
        ),
        (
            "switch",
            format!(
                "switch = {{ trigger = has_authority
		auth_a = {{ {a} {LEADER} }}
		default = {{ {b} {LEADER} }}
	}}"
            ),
        ),
        ("nested", {
            let nested = format!("if = {{ limit = {{ is_ai = yes }} {b} {LEADER} }}");
            let plain = format!("{b}\n\t\t{LEADER}");
            assert!(both.contains(&plain));
            both.replacen(&plain, &nested, 1)
        }),
        ("list", two(&both, "")),
        ("no list", format!("{a} {LEADER} {}", of_classes(&["BBB"]))),
        ("two lists", {
            let of_two = |class: &str| of_classes(&[class]);
            of_two("AAA") + &of_two("BBB")
        }),
        ("picked", {
            let named = |class: &str, name: &str| of(class).replace("= hers", &format!("= {name}"));
            let leader =
                |name: &str| LEADER.replace("event_target:hers", &format!("event_target:{name}"));
            format!(
                "random_list = {{ 10 = {{ {} }} 10 = {{ {} }} }} {}",
                named("AAA", "one"),
                named("BBB", "other"),
                two(&leader("one"), &leader("other")),
            )
        }),
    ];
    makes.extend(unknown.map(|other| (other, both.replacen(guard, other, 1))));
    for (shape, makes) in makes {
        let (_dir, gd) = install(&makes);
        let views = gd.paragon_views();
        let reason = refusal(only(&views, "ada"));
        assert_eq!(reason, Some(ParagonRefusal::LooksVary), "{shape}");
    }
}

/// The scripts leave the gender of someone of a species the save has to that species.
#[test]
fn one_of_a_fallen_empires_species_is_of_its_gender() {
    let makes = LEADER.replace("event_target:hers", &format!("event_target:{FALLEN}"));
    let unsaid = makes.replace("		gender = female\n", "");
    assert_ne!(makes, unsaid);
    let look = |makes: &str, gender: &str| {
        let (_dir, gd) = install(makes);
        let row = choice(&gd, &of_gender(gender), PLAYER);
        assert_eq!(row, choice(&gd, &of_gender(gender), PLAYER));
        let read = paragon(&row);
        assert_eq!(row.version.portrait.as_ref(), Some(&read.portrait));
        (
            read.gender.clone().expect("a gender"),
            read.portrait.clone(),
        )
    };
    let is = |gender: &str, portrait: &str| (gender.to_owned(), portrait.to_owned());
    assert_eq!(look(&makes, "male"), is("female", "a_f"));
    assert_eq!(look(&unsaid, "male"), is("male", "a_m"));
    assert_eq!(look(&unsaid, "female"), is("female", "a_f"));
    let rolled = look(&unsaid, "not_set");
    assert!(
        [is("male", "a_m"), is("female", "a_f")].contains(&rolled),
        "{rolled:?}"
    );
}

#[test]
fn a_class_no_portrait_is_drawn_for_is_passed_over() {
    let (_dir, gd) = install(&of_classes(&["BARE", "AAA", "BARE"]));
    let views = gd.paragon_views();
    let (read, ..) = added(only(&views, "ada"));
    assert_eq!(species(read).class, "AAA");
    // With every other ruled out they are of the empire's own.
    let row = choice(&gd, &of_class("AAA"), PLAYER);
    assert_eq!(species(paragon(&row)).class, "AAA");

    let (_dir, gd) = install(&of_classes(&["BARE"]));
    let views = gd.paragon_views();
    let reason = refusal(only(&views, "ada"));
    assert_eq!(reason, Some(ParagonRefusal::LooksVary));
}

#[test]
fn one_of_a_fallen_empires_species_is_of_the_saves() {
    let makes = LEADER.replace("event_target:hers", &format!("event_target:{FALLEN}"));
    let (_dir, gd) = install(&makes);
    let views = gd.paragon_views();
    let (read, ..) = added(only(&views, "ada"));
    assert_eq!(species(read).class, "NOR");
    assert_eq!(read.portrait, "nor1");

    // Without the target they are of a new species, as the views say.
    let without = common::open_4_4();
    assert_eq!(get_target_species(without.doc(), FALLEN), None);
    let row = choice(&gd, &without, PLAYER);
    assert_eq!(paragon(&row), read);

    let mut session = common::open_4_6();
    let held = get_target_species(session.doc(), FALLEN).expect("the species");
    let row = choice(&gd, &session, PLAYER);
    let read = paragon(&row).clone();
    let species = held.id;
    assert_eq!(read.species, ParagonSpecies::Held { species });
    assert_eq!(read.portrait, held.portrait);
    let country = PLAYER;
    let paragon = Box::new(read);
    session
        .apply(Op::AddParagon { country, paragon })
        .expect("added");
}

/// The face the picker shows is the one the added leader is drawn with.
#[test]
fn the_installs_paragons_look_the_same_before_and_after_an_add() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    for mut session in [common::open_4_4(), common::open_4_5(), common::open_4_6()] {
        for key in ["NAME_Tuborek", "NAME_survivalist_scru"] {
            let row = |session: &Session| {
                let rows = gd.paragon_choices(gd.paragon_views(), session, PLAYER);
                let mut rows = rows.expect("the paragons").into_iter();
                rows.find(|row| row.key == key).expect("a row")
            };
            let offered = row(&session);
            if matches!(paragon(&offered).species, ParagonSpecies::Held { .. }) {
                assert!(paragon(&offered).gender.is_some(), "{key}");
            }
            let country = PLAYER;
            let paragon = Box::new(paragon(&offered).clone());
            session
                .apply(Op::AddParagon { country, paragon })
                .expect("added");
            let added = row(&session);
            assert!(matches!(added.state, ParagonState::Alive { .. }), "{key}");
            assert!(offered.face.is_some(), "{key}");
            assert_eq!(added.face, offered.face, "{key}");
        }
    }
}

/// Every class Scru is made of has a portrait to roll.
#[test]
fn the_installs_scru_is_never_of_the_empires_class() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut classes = BTreeSet::new();
    for own in ["MAM", "REP", "AVI", "ART", "MOL", "TOX", "FUN", "PLANT"] {
        let session = of_class(own);
        let rows = gd.paragon_choices(gd.paragon_views(), &session, PLAYER);
        let mut rows = rows.expect("the paragons").into_iter();
        let row = rows.find(|row| row.key == "NAME_survivalist_scru");
        let row = row.expect("a row");
        let class = species(paragon(&row)).class.clone();
        assert_ne!(class, own);
        classes.insert(class);
    }
    assert!(classes.len() > 1, "{classes:?}");
}
