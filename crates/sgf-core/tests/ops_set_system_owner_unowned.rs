//! A system left with no owner, and one no empire owns given an outpost, on the three samples:
//! what is written, the graph and details, undo, and what is refused.

use sgf_core::entity::views::EntityKind;
use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common;
use crate::ops_delete_system::{NEXT, TWO_STARBASES, delete, open_4_6_edited};
use crate::ops_remove_planet::footprint;
use crate::ops_set_system_owner::{assert_fresh, block, country_text, hand, listed, value};
use common::diff::consistent_step;
use common::edit::{insert_after, planet_text, replace_once, system_text};
use common::spec::small;
use common::{
    assert_refusals, current, entity_text, free_spots, holds, open, open_4_5, open_4_6, planet_ids,
    reopened, text, warm,
};

/// The empire holding systems 67 and 402 of the 4.6 sample.
const OWNER: u32 = 251_658_242;

fn leave(system: u32) -> Op {
    Op::SetSystemOwner {
        system,
        country: None,
    }
}

fn owner(session: &Session, system: u32) -> Option<u32> {
    session.graph().systems[&system].owner
}

fn system_count(session: &Session, country: u32) -> u32 {
    let countries = &session.graph().countries;
    common::country(countries, country).system_count
}

/// The `starbases` list of `system`.
fn starbases(text: &str, system: u32) -> &str {
    block(text, &["galactic_object", &system.to_string(), "starbases"])
}

/// The first starbase of `system`, its ship and its fleet.
fn station(session: &Session, system: u32) -> (u32, u32, u32) {
    let text = text(session);
    let starbase: u32 = starbases(&text, system)
        .split_whitespace()
        .find_map(|word| word.parse().ok())
        .expect("a starbase");
    let row = block(&text, &["starbase_mgr", "starbases", &starbase.to_string()]);
    let ship = value(row, 3, "station").expect("a station");
    let ship_row = entity_text(session, EntityKind::Ship, ship);
    let fleet = value(&ship_row, 2, "fleet").expect("a fleet");
    (starbase, ship, fleet)
}

type Open = fn() -> Session;

/// Each sample's cases: a system no empire owns, and the empire it goes to.
const GIVEN: [(&str, Open, u32, u32); 5] = [
    ("4.4", open, 3, 0),
    ("4.4 of two stars", open, 33, 1),
    ("4.5", open_4_5, 5, 0),
    ("4.6", open_4_6, 0, 0),
    ("4.6 of three stars", open_4_6, 17, OWNER),
];

/// Each sample's cases: a system an empire owns with no colony in it. 67 has two starbases and
/// three stations, 18 of 4.4 three stars and 63 four stations.
const LEFT: [(&str, Open, u32); 6] = [
    ("4.4 of three stars", open, 18),
    ("4.4 with stations", open, 63),
    ("4.4 with no station", open, 0),
    ("4.5 with a citadel", open_4_5, 298),
    ("4.5 of three stars", open_4_5, 336),
    ("4.6 with a citadel", open_4_6, TWO_STARBASES),
];

#[test]
fn a_system_given_gets_an_outpost() {
    for (name, open, system, to) in [
        ("give_an_unowned_system_4_4", open as Open, 3, 0),
        ("give_an_unowned_system_4_6", open_4_6, 0, 0),
    ] {
        let mut session = open();
        let result = session.apply(hand(system, to)).expect(name);
        common::snapshot(name, &footprint(&session, &result, true));
    }
}

#[test]
fn a_system_left_loses_what_its_owner_holds_there() {
    for (name, open, system) in [
        ("leave_a_system_of_three_stars_4_4", open as Open, 18),
        (
            "leave_a_system_of_two_starbases_4_6",
            open_4_6,
            TWO_STARBASES,
        ),
    ] {
        let mut session = open();
        let result = session.apply(leave(system)).expect(name);
        common::snapshot(name, &footprint(&session, &result, false));
    }
}

#[test]
fn a_system_given_is_the_empires_and_undone_is_nobodys() {
    for (name, open, system, to) in GIVEN {
        let mut session = warm(open());
        let loaded = current(&session);
        let count = system_count(&session, to);
        assert_eq!(owner(&session, system), None, "{name}");
        let result = consistent_step(&mut session, name, hand(system, to));

        assert_eq!(owner(&session, system), Some(to), "{name}");
        assert_eq!(system_count(&session, to), count + 1, "{name}");
        assert!(result.details_stale.contains(&system), "{name}");
        assert!(
            result.touched.contains(&system),
            "{name}: the delta carries the system"
        );
        assert_fresh(&session, name);

        let (_, _, fleet) = station(&session, system);
        let star = planet_ids(&session, system)[0];
        let row = planet_text(&session, star);
        assert_eq!(value(&row, 3, "controller"), Some(to), "{name}");
        assert_eq!(value(&row, 3, "orbital_defence"), Some(fleet), "{name}");
        assert!(
            listed(&session, to, "controlled_planets").contains(&star),
            "{name}"
        );
        assert!(
            system_text(&session, system).contains(&format!("{fleet}")),
            "{name}: the system lists the fleet"
        );
        assert!(
            country_text(&session, to).contains(&format!("fleet={fleet}\n")),
            "{name}: the empire lists the fleet"
        );
        assert_eq!(owner(&reopened(&mut session), system), Some(to), "{name}");

        session.undo().expect(name);
        assert!(holds(&session, &loaded), "{name}: undo left something");
        assert_eq!(owner(&session, system), None, "{name}");
        assert_eq!(system_count(&session, to), count, "{name}");
        assert_fresh(&session, name);
    }
}

#[test]
fn a_system_left_is_nobodys_and_undone_is_its_owners() {
    for (name, open, system) in LEFT {
        let mut session = warm(open());
        let loaded = current(&session);
        let from = owner(&session, system).expect(name);
        let count = system_count(&session, from);
        let (_, _, fleet) = station(&session, system);
        let result = consistent_step(&mut session, name, leave(system));

        assert_eq!(owner(&session, system), None, "{name}");
        assert_eq!(system_count(&session, from), count - 1, "{name}");
        assert!(result.details_stale.contains(&system), "{name}");
        assert_fresh(&session, name);
        assert!(
            !country_text(&session, from).contains(&format!("fleet={fleet}\n")),
            "{name}: the owner lists the fleet"
        );
        let controlled = listed(&session, from, "controlled_planets");
        for planet in planet_ids(&session, system) {
            let row = planet_text(&session, planet);
            assert_ne!(value(&row, 3, "controller"), Some(from), "{name} {planet}");
            assert!(!controlled.contains(&planet), "{name} {planet}");
        }
        assert_eq!(owner(&reopened(&mut session), system), None, "{name}");

        session.undo().expect(name);
        assert!(holds(&session, &loaded), "{name}: undo left something");
        assert_eq!(owner(&session, system), Some(from), "{name}");
        assert_fresh(&session, name);
    }
}

/// A body its owner controls with no station at it.
#[test]
fn a_body_with_no_station_loses_its_controller() {
    let mut session = common::open_edited(|gamestate| {
        let bare = planet_text(&open(), 950);
        assert_eq!(value(&bare, 3, "controller"), None, "{bare}");
        let at = bare.find("\t\t\tlast_bombardment=").expect("a date");
        let end = at + bare[at..].find('\n').expect("its line") + 1;
        let mut controlled = bare.clone();
        controlled.insert_str(end, "\t\t\tcontroller=16777222\n");
        replace_once(gamestate, &bare, &controlled);
        insert_after(
            gamestate,
            &[
                "\ncountry=\n{\n",
                "\n\t16777222=\n\t{\n",
                "\n\t\tcontrolled_planets=\n\t\t{\n\t\t\t",
            ],
            "950 ",
        );
    });
    consistent_step(&mut session, "a bare body", leave(18));
    assert_eq!(value(&planet_text(&session, 950), 3, "controller"), None);
    assert!(!listed(&session, 16_777_222, "controlled_planets").contains(&950));
}

#[test]
fn a_system_given_left_and_given_again() {
    for (name, open, system, to) in GIVEN {
        let mut session = warm(open());
        let loaded = current(&session);
        consistent_step(&mut session, name, hand(system, to));
        let given = current(&session);
        consistent_step(&mut session, name, leave(system));
        assert_eq!(owner(&session, system), None, "{name}");
        consistent_step(&mut session, name, hand(system, to));
        assert_eq!(owner(&session, system), Some(to), "{name}");
        for _ in 0..3 {
            session.undo().expect(name);
        }
        assert!(holds(&session, &loaded), "{name}");

        session.apply(hand(system, to)).expect(name);
        assert!(holds(&session, &given), "{name}: a second give differs");
    }
}

/// The inverse is applied as an edit of its own, and so is the one it returns.
#[test]
fn the_inverse_takes_the_outpost_out_and_puts_it_back() {
    let mut session = open_4_6();
    let loaded = current(&session);
    let given = session.apply(hand(0, 0)).expect("give");
    let edited = text(&session);
    let undone = session.apply_inverse(given.inverse).expect("the inverse");
    assert!(holds(&session, &loaded));
    assert_eq!(owner(&session, 0), None);
    session.apply_inverse(undone.inverse).expect("its inverse");
    assert_eq!(text(&session), edited);
    assert_eq!(owner(&session, 0), Some(0));
    assert_fresh(&session, "the inverse of the inverse");
}

#[test]
fn two_systems_given_and_one_left() {
    let mut session = open();
    consistent_step(&mut session, "the first", hand(3, 0));
    consistent_step(&mut session, "the second", hand(5, 0));
    let (_, _, second) = station(&session, 5);
    consistent_step(&mut session, "left", leave(3));
    assert_eq!(owner(&session, 5), Some(0));
    assert_eq!(station(&session, 5).2, second);
    consistent_step(&mut session, "handed on", hand(5, 1));
    assert_eq!(owner(&session, 5), Some(1));
    assert_eq!(station(&session, 5).2, second);
}

/// The fleet and system ops take an outpost the editor built as they take any other.
#[test]
fn an_outpost_built_is_deleted_like_any_other() {
    let mut session = open_4_6();
    session.apply(hand(0, 0)).expect("give");
    let (_, _, fleet) = station(&session, 0);
    consistent_step(&mut session, "its fleet", Op::DeleteFleet { fleet });
    assert_eq!(owner(&session, 0), None);
    session.apply(hand(0, 0)).expect("give again");
    consistent_step(&mut session, "its system", delete(0));
}

/// The outpost goes ahead of a station no empire holds.
#[test]
fn an_outpost_comes_first_of_a_systems_starbases() {
    let mut session = open_4_5();
    let before = text(&session);
    let listed = starbases(&before, 140);
    assert!(listed.contains("4294967295 64"), "{listed}");
    consistent_step(&mut session, "beside a station", hand(140, 0));
    let (starbase, _, _) = station(&session, 140);
    assert!(
        starbases(&text(&session), 140).contains(&format!("{starbase} 64")),
        "the station keeps its place"
    );
    assert_eq!(owner(&session, 140), Some(0));
}

#[test]
fn what_cannot_be_written_is_refused() {
    let mut session = open_4_6();
    assert_refusals(
        &mut session,
        [
            (leave(0), "Haftorang #0 already has no owner"),
            (leave(9999), "system 9999 does not exist"),
            (
                hand(0, 1),
                "system 0 cannot change hands: it has no outpost design",
            ),
            (
                leave(196),
                "system 196 cannot change hands: it has a colony",
            ),
        ],
    );
    let mut session = open();
    assert_refusals(
        &mut session,
        [(
            leave(718),
            "system 718 cannot change hands: it has a colony",
        )],
    );
}

/// Colony 37 of country 3 in system 718, which country 1 occupies.
#[test]
fn a_system_with_an_occupied_colony_is_kept() {
    let mut session = common::open_edited(|gamestate| {
        let planets = planet_ids(&open(), 718);
        let row = planets
            .iter()
            .map(|&planet| planet_text(&open(), planet))
            .find(|row| value(row, 3, "colony") == Some(37))
            .expect("the colony's planet");
        let occupied = row.replace("\t\t\tcontroller=3\n", "\t\t\tcontroller=1\n");
        assert_ne!(row, occupied);
        replace_once(gamestate, &row, &occupied);
    });
    assert_refusals(
        &mut session,
        [(
            leave(718),
            "system 718 cannot change hands: it has a colony",
        )],
    );
}

/// Starbase 78 is the first of empire 1's outposts, in system 137.
#[test]
fn an_outpost_takes_its_condition_from_another_of_the_empires() {
    let mut session = open();
    let line = |text: &str, key: &str| {
        let line = text.lines().find(|l| l.starts_with(&format!("\t\t{key}=")));
        line.unwrap_or_else(|| panic!("{key}")).to_owned()
    };
    session.apply(hand(33, 1)).expect("give");
    let (_, ship, fleet) = station(&session, 33);
    let (first, other_ship, other_fleet) = station(&session, 137);
    assert_eq!(first, 78);
    for (kind, built, other, keys) in [
        (
            EntityKind::Ship,
            ship,
            other_ship,
            &["hitpoints", "shield_hitpoints", "armor_hitpoints"][..],
        ),
        (
            EntityKind::Fleet,
            fleet,
            other_fleet,
            &["hit_points", "military_power", "diplomacy_weight"],
        ),
    ] {
        let built = entity_text(&session, kind, built);
        let other = entity_text(&session, kind, other);
        for key in keys {
            assert_eq!(line(&built, key), line(&other, key));
        }
    }
}

/// An outpost in a system added since the save was opened keeps that system as it is.
#[test]
fn an_added_system_with_an_outpost_is_neither_rolled_again_nor_removed() {
    let mut session = open_4_6();
    let place = free_spots(&session, 1, 20.0)[0];
    let spec = small("Harbour", place, Vec::new());
    let added = Op::AddSystemFromSpec { spec: spec.clone() };
    session.apply(added).expect("add");
    consistent_step(&mut session, "an added system", hand(NEXT, OWNER));
    let (_, _, fleet) = station(&session, NEXT);
    let held = format!("system {NEXT} holds fleet {fleet}; move or delete it first");
    assert_refusals(
        &mut session,
        [
            (Op::ReplaceSystemFromSpec { system: NEXT, spec }, &*held),
            (Op::RemoveSystem { system: NEXT }, &*held),
        ],
    );
    consistent_step(&mut session, "left", leave(NEXT));
    session
        .apply(Op::RemoveSystem { system: NEXT })
        .expect("remove");
}

/// With no outpost to copy, the station starts on a bare hull.
#[test]
fn an_empires_first_outpost_starts_on_a_bare_hull() {
    let mut session = open_4_6_edited(|gamestate| {
        *gamestate = gamestate.replace(
            "level=\"starbase_level_outpost\"",
            "level=\"starbase_level_starport\"",
        );
    });
    consistent_step(&mut session, "a first outpost", hand(0, 0));
    let (_, ship, fleet) = station(&session, 0);
    let ship = entity_text(&session, EntityKind::Ship, ship);
    assert!(ship.contains("\t\thitpoints=5000\n"), "{ship}");
    assert!(!ship.contains("shield_hitpoints"), "{ship}");
    assert!(!ship.contains("armor_hitpoints"), "{ship}");
    let fleet = entity_text(&session, EntityKind::Fleet, fleet);
    assert!(fleet.contains("\t\thit_points=5000.00000\n"), "{fleet}");
}
