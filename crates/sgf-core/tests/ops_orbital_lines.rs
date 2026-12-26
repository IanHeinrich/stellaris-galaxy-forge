//! Adding an orbit line to a save system and removing one, on the 4.4, 4.5 and 4.6 samples:
//! each edit's diff, what the details read after a save and reopen, byte-exact undo, a move
//! that carries a line, and what is refused.

use sgf_core::format::save::details::HeuristicResolver;
use sgf_core::ops::{Op, OpError};
use sgf_core::session::Session;
use sgf_core::views::Capabilities;
use sgf_core::views::OrbitPlacement;
use sgf_core::views::details::SystemDetails;

use crate::common;
use crate::ops_move_planet::{body as planet, move_planet};
use common::diff::{consistent_step, report, round_trip};
use common::edit::{replace_once, system_text};
use common::spec::{SAMPLE_4_5, rerolled, small};
use common::{SAMPLE_4_5_LATE, open, open_3_4, open_4_5, open_4_6, planet_ids, text};

fn add(system: u32, orbit: f64, around: Option<u32>) -> Op {
    Op::AddOrbitalLine {
        system,
        orbit,
        around,
    }
}

fn remove(system: u32, line: u32) -> Op {
    Op::RemoveOrbitalLine { system, line }
}

fn details(session: &Session, system: u32) -> SystemDetails {
    let details = session.details().expect("details");
    details
        .resolve(system, &HeuristicResolver, false)
        .expect("the system's details")
}

/// A line as the details read it: its id, orbit and the body it is about.
type Line = (u32, f64, Option<u32>);

fn lines(session: &Session, system: u32) -> Vec<Line> {
    let lines = details(session, system).orbit_lines;
    lines.iter().map(|l| (l.id, l.orbit, l.around)).collect()
}

/// The save's `orbital_line` table as it now stands.
fn table(session: &Session) -> String {
    let text = text(session);
    let start = text.find("\norbital_line=\n{\n").expect("the table");
    let end = start + text[start..].find("\n}\n").expect("its end");
    text[start..end].to_owned()
}

fn line(id: u32, orbit: f64, around: Option<u32>) -> Line {
    (id, orbit, around)
}

/// One edit on a sample: its snapshot's name, the session and the op.
struct Case {
    name: &'static str,
    session: fn() -> Session,
    op: Op,
}

fn cases() -> Vec<Case> {
    vec![
        // Helito, 248, lists lines 3 to 10: the new one is 11, at its molten planet's orbit.
        Case {
            name: "add_about_the_centre_4_6",
            session: open_4_6,
            op: add(248, 115.0, None),
        },
        Case {
            name: "add_about_a_body_4_6",
            session: open_4_6,
            op: add(248, 30.0, Some(2793)),
        },
        // The 4.5 homeworld's system lists none: the list goes after its `planet` lines, and
        // the coordinate has no `randomized`, as the table's other entries.
        Case {
            name: "add_to_a_system_with_none_4_5",
            session: open_4_5,
            op: add(169, 40.0, None),
        },
        // The 4.4 table is empty, and the version writes no `randomized`.
        Case {
            name: "add_to_the_empty_table_4_4",
            session: open,
            op: add(217, 50.0, None),
        },
        Case {
            name: "remove_from_the_middle_4_6",
            session: open_4_6,
            op: remove(248, 5),
        },
        // Immutharan, 349, lists line 0 alone: the list goes with it.
        Case {
            name: "remove_the_last_4_6",
            session: open_4_6,
            op: remove(349, 0),
        },
        // Sirgogg's line 0 is about planet 57, which the save no longer holds.
        Case {
            name: "remove_a_line_about_a_planet_gone_4_5",
            session: open_4_5,
            op: remove(40, 0),
        },
    ]
}

#[test]
fn each_edit_is_written_as_the_game_writes_it() {
    for case in cases() {
        let mut session = (case.session)();
        let result = session.apply(case.op.clone()).expect(case.name);
        assert!(!result.reclassifies, "{}", case.name);
        common::snapshot(case.name, &report(&session, &result));
    }
}

#[test]
fn the_ids_the_edits_take() {
    let mut session = open_4_6();
    let added = session.apply(add(248, 115.0, None)).expect("add");
    assert_eq!(
        added.entry.description.to_string(),
        "Added an orbit line at orbit 115 to Helito #248"
    );
    assert_eq!(lines(&session, 248).last(), Some(&line(11, 115.0, None)));
    let kept = details(&session, 248).planets;
    let molten = kept.iter().find(|p| p.id == 2792).expect("planet 2792");
    assert_eq!(molten.kept_line, Some(11));

    let removed = session.apply(remove(248, 5)).expect("remove");
    assert!(
        removed
            .entry
            .description
            .to_string()
            .starts_with("Removed the orbit line at orbit 20 around ")
    );
    assert!(table(&session).contains("\n\t5=none\n"));
    assert!(lines(&session, 248).iter().all(|l| l.0 != 5));

    session.undo().expect("undo").expect("an edit");
    assert!(lines(&session, 248).contains(&line(5, 20.0, Some(2794))));

    session
        .apply(remove(248, 11))
        .expect("remove the added one");
    assert!(
        !table(&session).contains("\n\t11="),
        "an added line gives its slot back"
    );
    session.apply(add(248, 115.0, None)).expect("add it again");
    assert_eq!(lines(&session, 248).last(), Some(&line(11, 115.0, None)));
}

#[test]
fn the_details_read_each_system_s_lines_and_the_bodies_they_keep() {
    let session = open_4_6();
    assert_eq!(
        lines(&session, 45),
        [line(1, 30.0, None), line(2, 100.0, None)]
    );
    let planets = details(&session, 45).planets;
    let kept: Vec<(u32, Option<u32>)> = planets.iter().map(|p| (p.id, p.kept_line)).collect();
    assert_eq!(
        kept,
        [
            (795, Some(1)),
            (796, Some(1)),
            (797, Some(1)),
            (798, Some(2))
        ]
    );
    assert!(planets.iter().all(|p| p.own_line));
    let helito = lines(&session, 248);
    assert_eq!(helito.len(), 8);
    assert_eq!(helito[0], line(3, 15.0, Some(2793)));
    // A line outlives its planet.
    assert_eq!(lines(&open_4_5(), 40)[0], line(0, 12.0, Some(57)));
}

#[test]
fn a_saved_edit_reopens_with_its_lines() {
    for case in cases() {
        let mut session = (case.session)();
        let system = match case.op {
            Op::AddOrbitalLine { system, .. } | Op::RemoveOrbitalLine { system, .. } => system,
            _ => unreachable!(),
        };
        let before = lines(&session, system);
        session.apply(case.op.clone()).expect(case.name);
        let edited = lines(&session, system);
        assert_ne!(edited, before, "{}", case.name);
        let reopened = common::reopened(&mut session);
        assert_eq!(lines(&reopened, system), edited, "{}", case.name);
    }
}

#[test]
fn undo_puts_back_the_bytes_and_redo_writes_them_again() {
    for case in cases() {
        round_trip((case.session)(), case.op);
    }
    round_trip(
        open_4_6(),
        Op::Batch {
            description: sgf_core::message::Message::new("ops.moved").arg("what", "an orbit line"),
            ops: vec![remove(248, 9), add(248, 115.0, None)],
        },
    );
}

/// Stewarts Resolve lists line 2 at its G star's orbit, 100, and line 1 at 30, which its
/// three F stars share.
#[test]
fn a_moved_body_carries_the_line_at_its_orbit_unless_another_body_shares_it() {
    let mut session = open_4_6();
    let moved = session
        .apply(Op::MoveBody {
            system: 45,
            body: 798,
            radius: 120.0,
            angle: 30.0,
        })
        .expect("move the G star");
    assert!(
        moved
            .entry
            .description
            .to_string()
            .ends_with(", with its orbit line"),
        "{}",
        moved.entry.description
    );
    assert_eq!(lines(&session, 45)[1], line(2, 120.0, None));
    let star = details(&session, 45).planets;
    assert_eq!(
        star.iter().find(|p| p.id == 798).unwrap().kept_line,
        Some(2)
    );
    common::snapshot("move_carries_the_line_4_6", &report(&session, &moved));
    round_trip(
        open_4_6(),
        Op::MoveBody {
            system: 45,
            body: 798,
            radius: 120.0,
            angle: 30.0,
        },
    );

    let mut shared = open_4_6();
    let moved = shared
        .apply(Op::MoveBody {
            system: 45,
            body: 795,
            radius: 45.0,
            angle: 270.0,
        })
        .expect("move an F star");
    assert!(!moved.entry.description.to_string().contains("orbit line"));
    assert_eq!(lines(&shared, 45)[0], line(1, 30.0, None));
}

/// Helito's lines about a gas giant stand at its point, and go with it when it moves.
#[test]
fn a_line_about_a_moved_body_moves_with_it() {
    let mut session = open_4_6();
    session
        .apply(Op::MoveBody {
            system: 248,
            body: 2793,
            radius: 265.0,
            angle: 0.0,
        })
        .expect("move the gas giant");
    let text = text(&session);
    let start = text.find("\n\t3=\n\t{\n\t\torbit=15\n").expect("line 3");
    let entry = &text[start..start + 160];
    assert!(entry.contains("\t\t\tx=265\n\t\t\ty=0\n"), "{entry}");
}

#[test]
fn what_the_ops_refuse() {
    let mut session = open_4_6();
    let cases: Vec<(Op, &str)> = vec![
        (
            add(45, 100.0, None),
            "There's already an orbit line at orbit 100 round Stewarts Resolve #45.",
        ),
        (
            add(45, 100.004, None),
            "There's already an orbit line at orbit 100 round Stewarts Resolve #45.",
        ),
        (
            add(45, 0.0, None),
            "Use a number above 0 for an orbit line's orbit.",
        ),
        (add(45, f64::NAN, None), "Use a finite number."),
        (
            add(45, 10.0, Some(2793)),
            "Planet #2793 isn't in system #45.",
        ),
        (add(99_999, 10.0, None), "System #99999 doesn't exist."),
        (
            remove(45, 3),
            "There's no orbit line 3 in Stewarts Resolve #45.",
        ),
    ];
    common::assert_refusals(&mut session, cases);

    let mut old = open_3_4();
    assert!(!Capabilities::of(old.doc()).orbit_lines);
    let error = old
        .apply(add(0, 30.0, None))
        .expect_err("a 3.4 save has no table");
    assert!(
        matches!(error, OpError::MissingKey("orbital_line")),
        "{error:?}"
    );
    assert!(!old.doc().is_dirty());
}

/// The table entry of line `id`, as it now stands.
fn entry(session: &Session, id: u32) -> Option<String> {
    let table = table(session);
    let start = table.find(&format!("\n\t{id}=\n\t{{\n"))?;
    let end = start + 1 + table[start + 1..].find("\n\t}").expect("its end");
    Some(table[start..end].to_owned())
}

/// Moving Stewart's Resolve's G star onto its F stars' orbit, 30, where line 1 stands,
/// leaves line 2 at 100 rather than stack a second line there.
#[test]
fn a_move_onto_an_orbit_with_a_line_leaves_its_own_line() {
    let mut session = open_4_6();
    let moved = session
        .apply(Op::MoveBody {
            system: 45,
            body: 798,
            radius: 30.0,
            angle: 90.0,
        })
        .expect("move the G star");
    assert!(!moved.entry.description.to_string().contains("orbit line"));
    assert_eq!(
        lines(&session, 45),
        [line(1, 30.0, None), line(2, 100.0, None)]
    );
}

/// An added system's lines: a system renumbered by a removal points its lines at its new
/// id, a removed system's lines go, and a system rolled again loses the lines about its
/// old bodies, whose ids the new ones may take.
#[test]
fn added_systems_keep_their_lines_in_step() {
    let sample = SAMPLE_4_5;
    let first = sample.id;
    let mut session = (sample.open)();
    let second = small("Tau_Ceti", sample.spots[0], vec![first - 1]);
    for spec in [(sample.spike)(), second] {
        session
            .apply(Op::AddSystemFromSpec { spec })
            .expect("add a system");
    }
    let planet = planet_ids(&session, first + 1)[1];
    session
        .apply(add(first + 1, 10.0, Some(planet)))
        .expect("a line about the planet");
    let id = lines(&session, first + 1)[0].0;
    session
        .apply(Op::RemoveSystem { system: first })
        .expect("remove the first");
    let renumbered = entry(&session, id).expect("the line");
    assert!(
        renumbered.contains(&format!("origin={first}\n")),
        "{renumbered}"
    );
    assert_eq!(lines(&session, first), [line(id, 10.0, Some(planet))]);
    session
        .apply(Op::RemoveSystem { system: first })
        .expect("remove the renumbered one");
    assert_eq!(entry(&session, id), None);

    let mut rolled = (sample.open)();
    rolled
        .apply(Op::AddSystemFromSpec {
            spec: (sample.spike)(),
        })
        .expect("add the spike");
    let planet = planet_ids(&rolled, first)[1];
    rolled
        .apply(add(first, 10.0, Some(planet)))
        .expect("a line about the planet");
    rolled
        .apply(add(first, 300.0, None))
        .expect("a line about the centre");
    rolled
        .apply(Op::ReplaceSystemFromSpec {
            system: first,
            spec: rerolled((sample.spike)()),
        })
        .expect("roll it again");
    assert_eq!(lines(&rolled, first).len(), 1);
    assert_eq!(lines(&rolled, first)[0].2, None);
}

/// Helito's gas giant 2793 has line 3 about it: moved to Stewart's Resolve, the line goes
/// with it.
#[test]
fn a_line_about_a_planet_moved_to_another_system_goes_with_it() {
    let mut session = open_4_6();
    session
        .apply(Op::MoveBodyToSystem {
            body: 2793,
            to: 45,
            at: None,
        })
        .expect("move the gas giant");
    assert!(lines(&session, 248).iter().all(|l| l.0 != 3));
    assert!(lines(&session, 45).contains(&line(3, 15.0, Some(2793))));
    let moved = entry(&session, 3).expect("line 3");
    assert!(moved.contains("origin=45\n"), "{moved}");
}

/// Helito's molten planet 2792 alone at 115, given a line there, takes it to Immutharan,
/// unless Immutharan already has a line at the planet's new orbit.
#[test]
fn a_planet_moved_to_another_system_takes_the_line_at_its_orbit() {
    let to = |radius: f64| Op::MoveBodyToSystem {
        body: 2792,
        to: 349,
        at: Some(OrbitPlacement { radius, angle: 0.0 }),
    };
    let mut session = open_4_6();
    session.apply(add(248, 115.0, None)).expect("a line at 115");
    let moved = session.apply(to(200.0)).expect("move the planet");
    assert!(
        moved
            .entry
            .description
            .to_string()
            .contains("with its orbit line"),
        "{}",
        moved.entry.description
    );
    assert!(lines(&session, 248).iter().all(|l| l.0 != 11));
    assert!(lines(&session, 349).contains(&line(11, 200.0, None)));
    session.undo().expect("undo").expect("the move");
    assert!(lines(&session, 248).contains(&line(11, 115.0, None)));
    assert!(lines(&session, 349).iter().all(|l| l.0 != 11));

    let mut taken = open_4_6();
    taken.apply(add(248, 115.0, None)).expect("a line at 115");
    let moved = taken.apply(to(30.0)).expect("move onto Immutharan's line");
    assert!(!moved.entry.description.to_string().contains("orbit line"));
    assert!(lines(&taken, 248).contains(&line(11, 115.0, None)));
}

/// Helito's planet 1884 has lines 1, 2 and 3 about it, and Zevox has no lines: the move leaves
/// one list, with the line at the planet's own orbit in it when there is one.
#[test]
fn every_line_a_moved_planet_takes_goes_into_one_new_list() {
    const HELITO: u32 = 134;
    const ZEVOX: u32 = 87;
    let list = |ids: &str| format!("\t\torbital_line=\n\t\t{{\n\t\t\t{ids} \n\t\t}}\n");
    for own_line in [false, true] {
        let mut session = Session::open(SAMPLE_4_5_LATE).expect("open the late sample");
        let mut taken = String::from("1 2 3");
        if own_line {
            let orbit = planet(&session, HELITO, 1884).orbit.expect("its orbit");
            session.apply(add(HELITO, orbit, None)).expect("a line");
            let added = lines(&session, HELITO).last().expect("the line").0;
            taken = format!("{taken} {added}");
        }
        let [helito, zevox] = [HELITO, ZEVOX].map(|id| system_text(&session, id));
        consistent_step(&mut session, "lines", move_planet(1884, ZEVOX));
        let left = system_text(&session, HELITO);
        assert!(helito.contains("\t\t\t0 1 2 3 4 5 6 7 "), "{helito}");
        assert!(left.contains(&list("0 4 5 6 7")), "{left}");

        let last = "\t\tplanet=1434\n";
        let mut expected = zevox.replace(last, &format!("{last}\t\tplanet=1884\n{}", list(&taken)));
        replace_once(&mut expected, "inner_radius=373.81", "inner_radius=405");
        replace_once(&mut expected, "outer_radius=473.81", "outer_radius=505");
        assert_eq!(system_text(&session, ZEVOX), expected);
        session.undo().expect("undo").expect("the move");
        assert_eq!(system_text(&session, HELITO), helito);
        assert_eq!(system_text(&session, ZEVOX), zevox);
    }
}
