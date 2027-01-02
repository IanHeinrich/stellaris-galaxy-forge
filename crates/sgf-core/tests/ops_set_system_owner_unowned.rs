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

pub(crate) fn leave(system: u32) -> Op {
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

/// The `build_queue` of starbase `starbase` and the owner its row names.
fn queue(session: &Session, starbase: u32) -> (u32, Option<u32>) {
    let text = text(session);
    let row = block(&text, &["starbase_mgr", "starbases", &starbase.to_string()]);
    let queue = value(row, 3, "build_queue").expect("a queue");
    let path = ["construction", "queue_mgr", "queues", &queue.to_string()];
    (queue, value(block(&text, &path), 4, "owner"))
}

/// Whether queue `queue` stands as a tombstone.
fn queue_is_dead(session: &Session, queue: u32) -> bool {
    let text = text(session);
    let queues = block(&text, &["construction", "queue_mgr", "queues"]);
    queues.contains(&format!("\n\t\t\t{queue}=none\n"))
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

#[test]
fn undo_takes_the_outpost_out_and_redo_puts_it_back() {
    let mut session = open_4_6();
    let loaded = current(&session);
    session.apply(hand(0, 0)).expect("give");
    let edited = text(&session);
    session.undo().expect("undo").expect("an edit");
    assert!(holds(&session, &loaded));
    assert_eq!(owner(&session, 0), None);
    session.redo().expect("redo").expect("an edit");
    assert_eq!(text(&session), edited);
    assert_eq!(owner(&session, 0), Some(0));
    assert_fresh(&session, "the redo");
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
            (
                leave(0),
                "No need to make Haftorang #0 unowned, because nobody owns it.",
            ),
            (leave(9999), "System #9999 doesn't exist."),
            (
                hand(0, 1),
                "Can't give Haftorang #0 to empire #1, because the empire has no design to build an outpost from.",
            ),
            (
                leave(196),
                "Can't make Jor Mon Dir #196 unowned while it has a colony.",
            ),
        ],
    );
    let mut session = open();
    assert_refusals(
        &mut session,
        [(
            leave(718),
            "Can't make Roschon #718 unowned while it has a colony.",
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
            "Can't make Roschon #718 unowned while it has a colony.",
        )],
    );
}

/// The upgrade button works for the owner of the outpost's queue alone, so the queue follows
/// the outpost, one the op added as one the file held.
#[test]
fn an_outposts_queue_is_its_owners() {
    for (name, open, system, to) in GIVEN {
        let mut session = open();
        session.apply(hand(system, to)).expect(name);
        let (starbase, ship, _) = station(&session, system);
        let (id, owner) = queue(&session, starbase);
        assert_eq!(owner, Some(to), "{name}");
        let whole = text(&session);
        let row = block(
            &whole,
            &["construction", "queue_mgr", "queues", &id.to_string()],
        );
        assert_eq!(
            row,
            format!(
                "\t\t\t\towner={to}\n\t\t\t\tlocation=\n\t\t\t\t{{\n\t\t\t\t\ttype=0\n\t\t\t\t\tid={ship}\n\t\t\t\t}}\n\t\t\t\tsimultaneous=1\n\t\t\t\ttype=starbase\n"
            ),
            "{name}"
        );

        let receiver = if name.starts_with("4.4") { 3 } else { 11 };
        let receiver = if name.starts_with("4.6") { 1 } else { receiver };
        let mut saved = reopened(&mut session);
        for (label, session) in [("added", &mut session), ("reopened", &mut saved)] {
            assert_eq!(queue(session, starbase), (id, Some(to)), "{name} {label}");
            consistent_step(session, name, hand(system, receiver));
            assert_eq!(
                queue(session, starbase),
                (id, Some(receiver)),
                "{name} {label}"
            );
            consistent_step(session, name, leave(system));
            assert!(queue_is_dead(session, id), "{name} {label}");
        }
        session.undo().expect(name);
        assert_eq!(queue(&session, starbase), (id, Some(receiver)), "{name}");
        session.redo().expect(name);
        assert!(queue_is_dead(&session, id), "{name}");
    }
}

/// The fleet deleted, the queue goes with it, and the next outpost takes another.
#[test]
fn an_outposts_queue_goes_with_its_fleet() {
    let mut session = open_4_6();
    session.apply(hand(0, 0)).expect("give");
    let (starbase, _, fleet) = station(&session, 0);
    let (first, _) = queue(&session, starbase);
    consistent_step(&mut session, "its fleet", Op::DeleteFleet { fleet });
    assert!(queue_is_dead(&session, first));
    consistent_step(&mut session, "given again", hand(0, 0));
    let (starbase, _, _) = station(&session, 0);
    assert_eq!(queue(&session, starbase), (first + 1, Some(0)));
}

/// The drones of country 469762069 have station 209 at star 2726 of system 242.
#[test]
fn a_star_with_another_countrys_station_stays_that_countrys() {
    const DRONES: u32 = 469_762_069;
    let mut session = open_4_6();
    let star = planet_text(&session, 2726);
    let drones = country_text(&session, DRONES);
    consistent_step(&mut session, "beside a station", hand(242, 0));
    assert_eq!(owner(&session, 242), Some(0));
    let (_, _, fleet) = station(&session, 242);
    let row = planet_text(&session, 2726);
    assert_eq!(value(&row, 3, "controller"), Some(DRONES));
    assert_eq!(value(&row, 3, "orbital_defence"), Some(fleet));
    assert_eq!(value(&row, 3, "shipclass_orbital_station"), Some(209));
    assert!(!listed(&session, 0, "controlled_planets").contains(&2726));
    assert_eq!(country_text(&session, DRONES), drones);

    consistent_step(&mut session, "unowned again", leave(242));
    assert_eq!(owner(&session, 242), None);
    assert_eq!(planet_text(&session, 2726), star);
    assert_eq!(country_text(&session, DRONES), drones);
}

/// The 4.6 sample's nomad empire keeps its capital aboard an arkship of this type.
#[test]
fn a_system_with_a_capital_arkship_is_not_left() {
    let mut session = open_4_6_edited(|gamestate| {
        insert_after(
            gamestate,
            &["\nstarbase_mgr=\n", "\n\t\t3=\n\t\t{\n"],
            "\t\t\ttype=\"sarkship_capital\"\n",
        );
    });
    assert_refusals(
        &mut session,
        [(
            leave(402),
            "Can't change the owner of Yillion #402, because it holds an empire's capital.",
        )],
    );
}

/// No owner takes stations away, so it has to be asked for.
#[test]
fn a_payload_without_a_country_is_refused() {
    let read = |json: &str| serde_json::from_str::<Op>(json);
    let unowned = r#"{"type":"SetSystemOwner","system":5,"country":null}"#;
    assert_eq!(read(unowned).expect("a null country"), leave(5));
    let owned = r#"{"type":"SetSystemOwner","system":5,"country":3}"#;
    assert_eq!(read(owned).expect("a country"), hand(5, 3));
    for (json, reason) in [
        (
            r#"{"type":"SetSystemOwner","system":5}"#,
            "missing field `country`",
        ),
        (
            r#"{"type":"SetSystemOwner","system":5,"contry":3}"#,
            "unknown field `contry`",
        ),
    ] {
        let error = read(json).expect_err(json).to_string();
        assert!(error.contains(reason), "{error}");
    }
}

/// Starbase 78, whose ship is shot up, is the first of empire 1's outposts, in system 137.
#[test]
fn an_outpost_is_as_strong_as_an_undamaged_one_of_the_empires() {
    let whole = {
        let session = open();
        entity_text(&session, EntityKind::Ship, station(&session, 137).1)
    };
    let mut session = common::open_edited(|gamestate| {
        let mut shot_up = whole.clone();
        for (now, max) in [
            ("hitpoints", "5000"),
            ("shield_hitpoints", "900"),
            ("armor_hitpoints", "2900"),
        ] {
            assert!(
                whole.contains(&format!("\n\t\tmax_{now}={max}\n")),
                "{whole}"
            );
            replace_once(
                &mut shot_up,
                &format!("\n\t\t{now}={max}\n"),
                &format!("\n\t\t{now}=12\n"),
            );
        }
        replace_once(gamestate, &whole, &shot_up);
    });
    session.apply(hand(33, 1)).expect("give");
    let (first, _, other) = station(&session, 137);
    assert_eq!(first, 78);
    let (_, ship, fleet) = station(&session, 33);
    let ship = entity_text(&session, EntityKind::Ship, ship);
    for line in [
        "hitpoints=5000",
        "shield_hitpoints=900",
        "armor_hitpoints=2900",
    ] {
        assert!(ship.contains(&format!("\n\t\t{line}\n")), "{ship}");
    }
    let fleet = entity_text(&session, EntityKind::Fleet, fleet);
    assert!(fleet.contains("\n\t\thit_points=5000.00000\n"), "{fleet}");
    let other = entity_text(&session, EntityKind::Fleet, other);
    for key in ["military_power", "diplomacy_weight"] {
        let line = |text: &str| {
            let line = text.lines().find(|l| l.starts_with(&format!("\t\t{key}=")));
            line.expect(key).to_owned()
        };
        assert_eq!(line(&fleet), line(&other));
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
    let held = "Make Harbour #600 unowned first, because it has an empire's outpost.";
    let refused = || {
        let spec = spec.clone();
        [
            (Op::ReplaceSystemFromSpec { system: NEXT, spec }, held),
            (Op::RemoveSystem { system: NEXT }, held),
        ]
    };
    assert_refusals(&mut session, refused());

    let (_, _, fleet) = station(&session, NEXT);
    let away = Op::MoveFleet {
        fleet,
        system: 402,
        at: (30.0, 0.0),
        body: None,
    };
    consistent_step(&mut session, "its fleet elsewhere", away);
    assert_refusals(&mut session, refused());

    consistent_step(&mut session, "left", leave(NEXT));
    consistent_step(&mut session, "removed", Op::RemoveSystem { system: NEXT });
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
