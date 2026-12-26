//! What a leader who goes, or moves to another empire, is taken out of: an ideology they
//! speak for, the astral rift they explore with the fleet it holds, and the offices of an
//! empire whose fleet is deleted under them.

use sgf_core::entity::get_new_leader_defaults;
use sgf_core::entity::views::EntityKind;
use sgf_core::ops::{NewLeader, Op};
use sgf_core::projections::name::NameTemplate;
use sgf_core::session::Session;

use crate::common;
use crate::ops_delete_system::{HOMEWORLD, OCCIDAN, open_4_6_edited};
use common::damage::rewrite;
use common::diff::{consistent_step, snapshot_step};
use common::edit::{insert_after, replace_once};
use common::{current, entity_text, holds, open, open_4_6};

/// The 4.6 player's ruler, an official, and one of their envoys.
const OFFICIAL: u32 = 318_767_134;
const ENVOY: u32 = 67_108_891;
/// The 4.4 sample's science ship missing in action, its ship and its scientist, who are
/// country 16777223's, and the system they went missing from.
const EXPLORER: u32 = 557;
const EXPLORER_SHIP: u32 = 2437;
const EXPLORING: u32 = 546;
const LEFT_FROM: u32 = 451;
const NULL: u32 = 4_294_967_295;

fn dismiss(leader: u32) -> Op {
    Op::RemoveLeader { leader }
}

fn move_to(leader: u32, country: u32) -> Op {
    Op::SetLeaderEmpire { leader, country }
}

/// The 4.6 sample with an ideology whose advocates are the official and, when `both`, an
/// envoy, as a late 4.6 save has one.
fn advocating(both: bool) -> Session {
    open_4_6_edited(|text| {
        let more = if both {
            format!("{ENVOY} ")
        } else {
            String::new()
        };
        insert_after(
            text,
            &["\nideologies=\n{\n\tideologies=\n\t{\n"],
            &format!(
                "\t\t0=\n\t\t{{\n\t\t\ttype=\"militarist\"\n\t\t\torigin=0\n\t\t\tcustodian=0\n\t\t\tadopting_countries=\n\t\t\t{{\n\t\t\t\t0 \n\t\t\t}}\n\t\t\tcustody_cooldown_date=\t\t\t\"2200.01.01\"\n\t\t\tadvocates=\n\t\t\t{{\n\t\t\t\t{OFFICIAL} {more}\n\t\t\t}}\n\t\t}}\n"
            ),
        );
        let leader = format!("\n\t{OFFICIAL}=\n\t{{\n");
        insert_after(
            text,
            &[&leader, "\t\tclass=\"official\"\n"],
            "\t\tlocation=\n\t\t{\n\t\t\ttype=ideology\n\t\t\tassignment=ideology\n\t\t\tid=0\n\t\t\tposition=0\n\t\t}\n",
        );
    })
}

#[test]
fn an_advocate_leaves_their_ideology() {
    for (op, name) in [
        (dismiss(OFFICIAL), "dismissed_advocate"),
        (move_to(OFFICIAL, 1), "moved_advocate"),
    ] {
        let mut session = advocating(false);
        snapshot_step(&mut session, name, op.clone());
        assert!(!common::text(&session).contains("advocates="), "{name}");
        let mut session = advocating(true);
        consistent_step(&mut session, name, op);
        let left = format!("\t\t\tadvocates=\n\t\t\t{{\n\t\t\t\t{ENVOY} \n\t\t\t}}\n");
        assert!(common::text(&session).contains(&left), "{name}");
    }
}

/// The 4.4 sample with its missing science ship at an astral rift, the fleet and the rift as a
/// late 4.6 save has them, and `edit` applied to where the fleet went missing from.
fn exploring(edit: impl FnOnce(&mut String)) -> Session {
    common::open_edited(|text| {
        replace_once(
            text,
            "mia_type=mia_fleet_eaten",
            "mia_type=mia_explore_astral_rift",
        );
        insert_after(
            text,
            &["\nfleet=\n{\n", "\n\t557=\n\t{\n", "\t\torder_id=83\n"],
            "\t\tcurrent_order=\n\t\t{\n\t\t\texplore_astral_rift_fleet_order=\n\t\t\t{\n\t\t\t\tcan_reach=yes\n\t\t\t\torder_id=82\n\t\t\t\tcommissioner=4294967295\n\t\t\t\tastral_rift=0\n\t\t\t\tprogress=23.333\n\t\t\t}\n\t\t}\n",
        );
        insert_after(
            text,
            &["\nastral_rifts=\n{\n", "\trifts=\n\t{\n"],
            &format!(
                "\t\t0=\n\t\t{{\n\t\t\tcoordinate=\n\t\t\t{{\n\t\t\t\tx=-61.64775\n\t\t\t\ty=65.88745\n\t\t\t\torigin={LEFT_FROM}\n\t\t\t}}\n\t\t\towner={NULL}\n\t\t\texplorer_fleet={EXPLORER}\n\t\t\tleader={EXPLORING}\n\t\t\texplorer=16777223\n\t\t\tclues=1\n\t\t\tdays_left=68\n\t\t\tevent_choice=\"astral_rift.2010\"\n\t\t\tstatus=in_progress\n\t\t\ttype=\"research_lab\"\n\t\t}}\n"
            ),
        );
        edit(text);
    })
}

/// The point fleet `fleet` was at when it went missing, as the 4.4 sample writes it.
const MIA_FROM: &str =
    "\t\tmia_from=\n\t\t{\n\t\t\tx=-61.64775\n\t\t\ty=65.88745\n\t\t\torigin=451\n\t\t}\n";

/// Whether system `system` lists the explorer in `fleet_presence`.
fn present(session: &Session, system: u32) -> bool {
    let text = entity_text(session, EntityKind::System, system);
    let list = text.split("\t\tfleet_presence=\n").nth(1);
    let list = list.and_then(|rest| rest.split('}').next());
    list.is_some_and(|list| list.split_whitespace().any(|id| id == EXPLORER.to_string()))
}

/// The explorer's ship is no use to the player where the game keeps it while it explores, so it
/// comes back to where it left, idle.
#[test]
fn an_explorers_fleet_comes_back_from_the_rift() {
    for (op, name) in [
        (dismiss(EXPLORING), "dismissed_explorer"),
        (move_to(EXPLORING, 0), "moved_explorer"),
    ] {
        let mut session = exploring(|_| {});
        assert!(!present(&session, LEFT_FROM));
        snapshot_step(&mut session, name, op);
        assert!(present(&session, LEFT_FROM), "{name}");
        let fleet = entity_text(&session, EntityKind::Fleet, EXPLORER);
        for gone in [
            "return_date=",
            "mia=yes",
            "current_order=",
            "visual_height=",
        ] {
            assert!(!fleet.contains(gone), "{name}: {gone}");
        }
        assert!(fleet.contains("\t\t\tvalid_for_combat=yes\n"), "{name}");
        let ship = entity_text(&session, EntityKind::Ship, EXPLORER_SHIP);
        assert!(!ship.contains("leader="), "{name}");
        assert_eq!(ship.matches("\t\t\torigin=451\n").count(), 2, "{name}");
        let text = common::text(&session);
        assert!(text.contains("\t\t\texplorer_fleet=4294967295\n\t\t\tleader=4294967295\n"));
        // The fleet takes orders again.
        let go = Op::MoveFleet {
            fleet: EXPLORER,
            system: 526,
            at: (10.0, 10.0),
            body: None,
        };
        consistent_step(&mut session, name, go);
    }
}

/// With no system to go back to, the fleet comes out at its owner's capital.
#[test]
fn a_fleet_with_nowhere_to_return_to_goes_to_the_capital() {
    for (name, left) in [
        ("missing", String::new()),
        ("null", MIA_FROM.replace("=451", "=4294967295")),
        ("gone", MIA_FROM.replace("=451", "=999999")),
    ] {
        let mut session = exploring(|text| replace_once(text, MIA_FROM, &left));
        let country = common::country(&session.graph().countries, 16_777_223);
        let home = country.capital_system.expect("its capital");
        consistent_step(&mut session, name, dismiss(EXPLORING));
        assert!(present(&session, home), "{name}");
        let ship = entity_text(&session, EntityKind::Ship, EXPLORER_SHIP);
        let origin = format!("\t\t\torigin={home}\n");
        assert_eq!(ship.matches(&origin).count(), 2, "{name}");
    }
}

/// An empire without a capital has the fleet come out in the system nearest to where it is
/// missing.
#[test]
fn a_fleet_with_no_capital_goes_to_the_nearest_system() {
    let mut session = exploring(|text| {
        replace_once(text, MIA_FROM, "");
        without_capital(text, 16_777_223);
    });
    consistent_step(&mut session, "no_capital", dismiss(EXPLORING));
    assert!(present(&session, LEFT_FROM));
}

/// A system whose position can't be read stands nowhere, and not at the galaxy's centre, which
/// this fleet is near.
#[test]
fn a_fleet_does_not_go_to_a_system_whose_position_cant_be_read() {
    const NEAREST: u32 = 268;
    let mut session = exploring(|text| {
        replace_once(text, MIA_FROM, "");
        without_capital(text, 16_777_223);
        let missing = "\t\t\t\tx=-116.91\n\t\t\t\ty=-226.08\n\t\t\t\torigin=4294967295\n";
        let near = "\t\t\t\tx=1\n\t\t\t\ty=1\n\t\t\t\torigin=4294967295\n";
        replace_once(text, missing, near);
        let position = "\n\t\t\tx=-116.91\n";
        rewrite(
            text,
            "galactic_object",
            LEFT_FROM,
            position,
            "\n\t\t\tx=far\n",
        );
    });
    consistent_step(&mut session, "no_place", dismiss(EXPLORING));
    assert!(present(&session, NEAREST));
}

/// Make the capital of country `country` the null colony.
fn without_capital(text: &mut String, country: u32) {
    set_capital(text, country, NULL);
}

fn set_capital(text: &mut String, country: u32, colony: u32) {
    let table = text.find("\ncountry=\n{\n").expect("the countries");
    let key = format!("\n\t{country}=\n\t{{\n");
    let start = table + text[table..].find(&key).expect("the country");
    let line = "\n\t\tcapital=";
    let start = start + text[start..].find(line).expect("its capital") + line.len();
    let end = start + text[start..].find('\n').expect("a line");
    text.replace_range(start..end, &colony.to_string());
}

/// The 4.4 player's scientist goes with the ship they command, and nothing goes on naming them.
#[test]
fn a_deleted_fleets_leader_leaves_their_offices() {
    let scientist = 687_865_873_u32;
    let mut session = common::open_edited(|text| {
        replace_once(
            text,
            "\n\t\truler=671088662\n",
            &format!("\n\t\truler={scientist}\n"),
        );
        for (anchors, line) in [
            (&["\nsaved_leaders=\n{\n"][..], "\tsgf_saved="),
            (
                &["\ncountry=\n{\n", "\n\t\tgovernment=\n\t\t{\n"],
                "\t\t\their=",
            ),
        ] {
            insert_after(text, anchors, &format!("{line}{scientist}\n"));
        }
    });
    consistent_step(&mut session, "offices", Op::DeleteFleet { fleet: 1 });
    let id = scientist.to_string();
    let text = common::text(&session);
    let naming: Vec<&str> = text
        .lines()
        .filter(|line| line.split([' ', '\t', '=']).any(|word| word == id))
        .collect();
    assert_eq!(naming, [format!("\t{scientist}=none")]);
}

/// Fleet 130 of the 4.6 sample goes with system 12, and leaves the rift it explores in another.
#[test]
fn a_deleted_systems_fleet_leaves_its_rift() {
    let mut session = open_4_6_edited(|text| {
        let row = "\t\t0=\n\t\t{\n\t\t\tcoordinate=\n\t\t\t{\n\t\t\t\tx=10\n\t\t\t\ty=10\n\t\t\t\torigin=459\n\t\t\t}\n\t\t\texplorer_fleet=130\n\t\t\tleader=67108889\n\t\t\texplorer=0\n\t\t\tstatus=in_progress\n\t\t}\n";
        insert_after(text, &["\nastral_rifts=\n{\n", "\trifts=\n\t{\n"], row);
    });
    consistent_step(&mut session, "rift", Op::DeleteSystem { system: 12 });
    let left = "\t\t\texplorer_fleet=4294967295\n\t\t\tleader=4294967295\n\t\t\texplorer=4294967295\n\t\t\tstatus=waiting_for_explorer\n";
    assert!(common::text(&session).contains(left));
}

/// The 4.6 player's science ship exploring a rift in Occidan, where it went missing from.
fn exploring_occidan(edit: impl FnOnce(&mut String)) -> Session {
    open_4_6_edited(|text| {
        let table = text.find("\nfleet=\n{\n").expect("the fleets");
        let start = table + text[table..].find("\n\t1=\n\t{\n").expect("fleet 1");
        let end = start + text[start..].find("\n\t}\n").expect("its end");
        let mut fleet = text[start..end].to_owned();
        let nowhere = "\t\t\tx=0\n\t\t\ty=0\n\t\t\torigin=4294967295\n\t\t\trandomized=no\n";
        for (from, to) in [
            (
                format!("\t\tmia_from=\n\t\t{{\n{nowhere}"),
                format!(
                    "\t\tcurrent_order=\n\t\t{{\n\t\t\texplore_astral_rift_fleet_order=\n\t\t\t{{\n\t\t\t\tastral_rift=0\n\t\t\t}}\n\t\t}}\n\t\treturn_date=\t\t\"9999.01.01\"\n\t\tmia_from=\n\t\t{{\n\t\t\tx=10\n\t\t\ty=20\n\t\t\torigin={OCCIDAN}\n\t\t\trandomized=no\n"
                ),
            ),
            (
                "\t\t\t\tx=27.2\n\t\t\t\ty=-29.2\n\t\t\t\torigin=459\n\t\t\t\trandomized=no\n"
                    .to_owned(),
                format!(
                    "\t\t\t\tx=27.2\n\t\t\t\ty=-29.2\n\t\t\t\torigin={NULL}\n\t\t\t\trandomized=yes\n\t\t\t\tvisual_height=3.65056\n"
                ),
            ),
            (
                "\t\t\tvalid_for_combat=yes\n".to_owned(),
                "\t\t\tmia=yes\n".to_owned(),
            ),
            (
                "\t\tcommanding_armada=none".to_owned(),
                "\t\tcommanding_armada=none\n\t\tmia_type=mia_explore_astral_rift".to_owned(),
            ),
        ] {
            replace_once(&mut fleet, &from, &to);
        }
        text.replace_range(start..end, &fleet);
        replace_once(
            text,
            "\t\tfleet_presence=\n\t\t{\n\t\t\t0 1 2 ",
            "\t\tfleet_presence=\n\t\t{\n\t\t\t0 2 ",
        );
        let ship = "\t\t\tx=27.2\n\t\t\ty=-29.2\n\t\t\torigin=459\n";
        let table = text.find("\nships=\n{\n").expect("the ships");
        let start = table + text[table..].find("\n\t1=\n\t{\n").expect("ship 1");
        let end = start + text[start..].find("\n\t}\n").expect("its end");
        let away = text[start..end].replace(ship, &ship.replace("=459", "=4294967295"));
        text.replace_range(start..end, &away);
        let row = format!(
            "\t\t0=\n\t\t{{\n\t\t\tcoordinate=\n\t\t\t{{\n\t\t\t\tx=10\n\t\t\t\ty=20\n\t\t\t\torigin={OCCIDAN}\n\t\t\t}}\n\t\t\texplorer_fleet=1\n\t\t\tleader=67108890\n\t\t\texplorer=0\n\t\t\tstatus=in_progress\n\t\t}}\n"
        );
        insert_after(text, &["\nastral_rifts=\n{\n", "\trifts=\n\t{\n"], &row);
        edit(text);
    })
}

/// The system goes with the rift, and the science ship that explored it comes out at the capital,
/// with its leader.
#[test]
fn a_deleted_rifts_explorer_goes_to_the_capital() {
    let mut session = exploring_occidan(|_| {});
    snapshot_step(
        &mut session,
        "deleted_rift",
        Op::DeleteSystem { system: OCCIDAN },
    );
    let text = common::text(&session);
    assert!(text.contains("\t\t0=none\n"));
    let fleet = entity_text(&session, EntityKind::Fleet, 1);
    assert!(!fleet.contains("return_date="));
    let ship = entity_text(&session, EntityKind::Ship, 1);
    assert_eq!(ship.matches("\t\t\torigin=459\n").count(), 2);
    assert!(ship.contains("leader=67108890"));
}

/// An empire whose capital is on an arkship has the explorer come out beside it, and one with
/// no capital in the system nearest to where the explorer is missing.
#[test]
fn a_deleted_rifts_explorer_is_never_stranded() {
    // The colony of the sample's nomads, whose arkship is in system 349.
    for (name, capital, system, at) in [
        (
            "arkship",
            1,
            349,
            Some("\t\t\tx=157.5264\n\t\t\ty=-180.144\n"),
        ),
        ("no_capital", NULL, 507, None),
    ] {
        let mut session = exploring_occidan(|text| set_capital(text, 0, capital));
        consistent_step(&mut session, name, Op::DeleteSystem { system: OCCIDAN });
        let ship = entity_text(&session, EntityKind::Ship, 1);
        let origin = format!("\t\t\torigin={system}\n");
        assert_eq!(ship.matches(&origin).count(), 2, "{name}");
        assert!(at.is_none_or(|at| ship.contains(at)), "{name}: {ship}");
        let fleet = entity_text(&session, EntityKind::Fleet, 1);
        assert!(!fleet.contains("return_date="), "{name}");
    }
}

/// Two explorers of the deleted system's rifts who come out in one system, which had no fleet,
/// are in one `fleet_presence` there.
#[test]
fn two_explorers_come_back_to_one_list() {
    const SECOND: u32 = 4_000_000;
    const EMPTY: u32 = 1;
    let mut session = exploring_occidan(|text| {
        let left = |system: u32| format!("\t\t\tx=10\n\t\t\ty=20\n\t\t\torigin={system}\n");
        let rifts = "\nastral_rifts=\n{\n\trifts=\n\t{\n";
        let start = text.find(rifts).expect("the rifts") + rifts.len();
        let end = start + text[start..].find("\n\t\t}\n").expect("the rift's end") + 5;
        let rift = text[start..end]
            .replacen("\t\t0=", "\t\t1=", 1)
            .replace("fleet=1\n", &format!("fleet={SECOND}\n"));
        text.insert_str(end, &rift);
        let fleets = text.find("\nfleet=\n{\n").expect("the fleets");
        let start = fleets + text[fleets..].find("\n\t1=\n").expect("fleet 1") + 1;
        let end = start + text[start..].find("\n\t}\n").expect("its end") + 4;
        let first = text[start..end].replace(&left(OCCIDAN), &left(EMPTY));
        let second = first.replacen("\t1=", &format!("\t{SECOND}="), 1).replacen(
            "\t\tships=\n\t\t{\n\t\t\t1 \n",
            "\t\tships=\n\t\t{\n",
            1,
        );
        text.replace_range(start..end, &format!("{first}{second}"));
    });
    let empty = entity_text(&session, EntityKind::System, EMPTY);
    assert!(!empty.contains("fleet_presence="));
    let delete = Op::DeleteSystem { system: OCCIDAN };
    consistent_step(&mut session, "two_explorers", delete);
    let now = entity_text(&session, EntityKind::System, EMPTY);
    let list = format!("\t\tfleet_presence=\n\t\t{{\n\t\t\t1 {SECOND} \n\t\t}}\n");
    assert_eq!(now.matches("fleet_presence=").count(), 1, "{now}");
    assert!(now.contains(&list), "{now}");
}

fn new_leader(session: &Session, name: &str) -> Box<NewLeader> {
    let defaults = get_new_leader_defaults(session.doc(), 0)
        .expect("the player")
        .expect("one with leaders");
    Box::new(NewLeader {
        class: "scientist".to_owned(),
        species: defaults.species,
        portrait: defaults.portrait,
        name: NameTemplate {
            key: name.to_owned(),
            literal: true,
            ..NameTemplate::default()
        },
        age: 30,
        level: 1,
        ..NewLeader::default()
    })
}

/// Hire a new leader in `country` and return their id.
fn add(session: &mut Session, country: u32, name: &str) -> u32 {
    let leader = new_leader(session, name);
    session
        .apply(Op::AddLeader { country, leader })
        .expect("added");
    let text = common::text(session);
    let line = text
        .lines()
        .find_map(|line| line.strip_prefix("last_created_leader="));
    line.expect("the counter").parse().expect("an id")
}

/// A leader added to a pre-FTL country goes with its homeworld, and undo writes them back over
/// the tombstone they left.
#[test]
fn an_added_leader_comes_back_with_their_country() {
    for mut session in [open_4_6(), dismissed_first()] {
        add(&mut session, 234_881_050, "Io");
        let before = current(&session);
        let system = HOMEWORLD;
        session.apply(Op::DeleteSystem { system }).expect("deleted");
        session.undo().expect("undo").expect("the deletion");
        assert!(holds(&session, &before));
    }
}

/// An added leader dismissed gives back the tombstone they took, at the end of the table or
/// before another added leader.
#[test]
fn an_added_leader_gives_back_the_tombstone_they_took() {
    let slot = |id: u32| id & 0xFF_FFFF;
    let mut session = open_4_6();
    let ids = ["Io", "Ganymede"].map(|name| add(&mut session, 234_881_050, name));
    let system = HOMEWORLD;
    session.apply(Op::DeleteSystem { system }).expect("deleted");
    // The country's own leaders left the lower slots.
    let mut standing = Vec::new();
    let first = loop {
        let before = current(&session);
        let id = add(&mut session, 0, "Callisto");
        if slot(id) == slot(ids[0]) {
            standing.push(before);
            break id;
        }
    };
    standing.push(current(&session));
    let last = add(&mut session, 0, "Europa");
    assert_eq!(slot(last), slot(ids[1]));
    // The first goes while the second follows, and comes back.
    let before = current(&session);
    session.apply(dismiss(first)).expect("dismissed");
    session.undo().expect("undo").expect("the dismissal");
    assert!(holds(&session, &before));
    for (leader, before) in [(last, &standing[1]), (first, &standing[0])] {
        session.apply(dismiss(leader)).expect("dismissed");
        assert!(holds(&session, before));
    }
}

/// The 4.6 sample without the player's official, whose slot is the next to take.
fn dismissed_first() -> Session {
    let mut session = open_4_6();
    session.apply(dismiss(OFFICIAL)).expect("dismissed");
    session
}

/// Undoing the dismissal of an added leader writes back every byte: with a later add standing,
/// after a move and a change of date, and with another dismissed before them.
#[test]
fn an_added_leader_dismissed_comes_back_as_they_stood() {
    for start in [open, open_4_6, dismissed_first] {
        let mut session = start();
        let ids = ["Io", "Ganymede", "Callisto"].map(|name| add(&mut session, 0, name));
        session.apply(move_to(ids[0], 1)).expect("moved");
        let date = "2210.03.04".parse().expect("a date");
        session.apply(Op::SetDate { date }).expect("a date");
        for order in [[0, 1, 2], [2, 1, 0], [1, 2, 0]] {
            let mut session = session.clone();
            let mut undone = Vec::new();
            for place in order {
                let before = current(&session);
                session.apply(dismiss(ids[place])).expect("dismissed");
                undone.push(before);
            }
            for before in undone.into_iter().rev() {
                let gone = current(&session);
                session.undo().expect("undo").expect("the dismissal");
                assert!(holds(&session, &before), "{order:?}");
                session.redo().expect("redo").expect("the dismissal");
                assert!(holds(&session, &gone), "{order:?}");
                session.undo().expect("undo").expect("the dismissal");
            }
        }
    }
}
