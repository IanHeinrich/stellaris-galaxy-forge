//! Edits on and beside a system or a nebula of which a part can't be read. An edit that would have
//! to work something out from that part is refused, and one that writes the part anew is not. In
//! the 4.6 sample system 1 has lanes to 84, 100 and 121.

use std::fmt::Write as _;

use sgf_core::message::Message;
use sgf_core::ops::{LanePair, Op, SystemMove};
use sgf_core::session::Session;

use crate::common;
use common::damage::{NONSENSE, rewrite, section, spoil};
use common::diff::round_trip_step;
use common::line_diff::line_diff;
use common::spec::dorellion;
use common::{SAMPLE_4_6, current, open_4_6, open_edited_sample};

/// The sample with the position of system `id` made unreadable.
fn unplaced(id: u32, x: &str) -> Session {
    open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        rewrite(
            gamestate,
            "galactic_object",
            id,
            &format!("x={x}\n"),
            "x=far\n",
        );
    })
}

/// The sample with the length of the first lane of system 1, to 121, under another key.
fn unmeasured() -> Session {
    open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        rewrite(gamestate, "galactic_object", 1, "length=", "size=");
    })
}

/// The sample with `from` in its first nebula written `to`.
fn clouded(from: &str, to: &str) -> Session {
    open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        let nebula = section(gamestate, "nebula");
        let at = nebula.start + gamestate[nebula].find(from).expect("the text to rewrite");
        gamestate.replace_range(at..at + from.len(), to);
    })
}

/// What each of `ops`, applied on its own to `open`'s save, says and the lines it takes and
/// writes, or why it is refused. An edit that is undone leaves the file as it was.
fn report(open: impl Fn() -> Session, ops: &[Op]) -> String {
    let mut out = String::new();
    for op in ops {
        let mut session = open();
        let label = format!("{op:?}");
        writeln!(out, "{}", label.lines().next().unwrap_or_default()).unwrap();
        let before = current(&session);
        if let Err(refused) = session.clone().apply(op.clone()) {
            writeln!(out, "  refused: {refused}\n").unwrap();
            continue;
        }
        let result = round_trip_step(&mut session, &label, op.clone());
        writeln!(out, "  {}", result.entry.description).unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        let diff = line_diff(&text(&before), &text(&current(&session)), ("", ""));
        for line in diff.lines().filter(|line| line.starts_with(['+', '-'])) {
            if !line.starts_with("+++") && !line.starts_with("---") {
                writeln!(out, "  {}", line.replace('\t', " ")).unwrap();
            }
        }
        out.push('\n');
    }
    out
}

fn moved(system: u32, x: f64, y: f64) -> SystemMove {
    SystemMove { system, x, y }
}

fn pair(a: u32, b: u32) -> LanePair {
    LanePair {
        a,
        b,
        bridge: false,
    }
}

#[test]
fn edits_beside_a_system_whose_position_cant_be_read() {
    let ops = [
        // Moving the system itself says where it is, and is how a player repairs it.
        Op::MoveSystem {
            system: 1,
            x: 250.0,
            y: 10.0,
        },
        Op::MoveSystem {
            system: 121,
            x: 220.0,
            y: 25.0,
        },
        Op::MoveSystems {
            moves: vec![moved(1, 250.0, 10.0)],
        },
        Op::MoveSystems {
            moves: vec![moved(1, 10.0, 10.0), moved(121, 220.0, 25.0)],
        },
        Op::RotateSystems {
            systems: vec![1, 121],
            pivot: (0.0, 0.0),
            degrees: 90.0,
            nebulae: false,
        },
        Op::RotateSystems {
            systems: vec![1],
            pivot: (0.0, 0.0),
            degrees: 90.0,
            nebulae: false,
        },
        Op::SwapSystems {
            system: 1,
            with: 162,
        },
        Op::AddLane {
            a: 1,
            b: 162,
            bridge: false,
        },
        Op::AddLanes {
            from: 162,
            to: vec![(1, false), (100, false)],
        },
        Op::AddLanes {
            from: 1,
            to: vec![(162, false), (573, false)],
        },
        Op::AddLanePairs {
            lanes: vec![pair(1, 162), pair(100, 162)],
        },
        Op::AddLanePairs {
            lanes: vec![pair(1, 162)],
        },
        Op::RemoveLane { a: 1, b: 121 },
        Op::NormaliseLaneLength { a: 1, b: 121 },
    ];
    let report = report(|| unplaced(1, "256.41"), &ops);
    common::snapshot("near_unread_system", &report);
}

#[test]
fn a_member_of_a_nebula_whose_position_cant_be_read_is_moved_before_the_nebula_changes() {
    let nebula = |x: f64, y: f64| Op::MoveNebula { index: 0, x, y };
    let ops = [
        Op::MoveSystem {
            system: 166,
            x: -200.0,
            y: 0.0,
        },
        nebula(-323.08, 6.0),
        Op::SetNebulaRadius {
            index: 0,
            radius: 5.0,
        },
        Op::RemoveNebula { index: 0 },
    ];
    let position = position_x(166);
    let report = report(|| unplaced(166, &position), &ops);
    common::snapshot("near_unread_member", &report);
}

/// The `x` system `id` has in the sample, as the save writes it.
fn position_x(id: u32) -> String {
    open_4_6().graph().systems[&id].x.to_string()
}

#[test]
fn edits_beside_a_lane_whose_length_cant_be_read() {
    let ops = [
        Op::MoveSystem {
            system: 121,
            x: 220.0,
            y: 25.0,
        },
        Op::MoveSystems {
            moves: vec![moved(1, 250.0, 10.0), moved(121, 220.0, 25.0)],
        },
        Op::NormaliseLaneLength { a: 1, b: 121 },
        Op::NormaliseLaneLengths {
            systems: vec![1, 121],
        },
        Op::RemoveLane { a: 1, b: 121 },
    ];
    common::snapshot("near_unread_length", &report(unmeasured, &ops));
}

#[test]
fn a_nebula_whose_centre_or_radius_cant_be_read_is_moved_and_resized() {
    let ops = [
        // Nearer system 18 and out of reach of system 166.
        Op::MoveNebula {
            index: 0,
            x: -323.08,
            y: 6.0,
        },
        Op::SetNebulaRadius {
            index: 0,
            radius: 10.0,
        },
        Op::MoveSystem {
            system: 166,
            x: -200.0,
            y: 0.0,
        },
    ];
    let centre = report(|| clouded("x=-323.08", "x=far"), &ops);
    common::snapshot("near_unread_centre", &centre);
    let radius = report(|| clouded("radius=30", "radius=wide"), &ops);
    common::snapshot("near_unread_radius", &radius);
}

/// A new system keeps its distance from those whose place is known, and is refused with a lane to
/// one whose place isn't.
#[test]
fn a_system_is_added_beside_one_whose_position_cant_be_read() {
    let near = |lanes: &[u32]| {
        let mut spec = dorellion();
        (spec.x, spec.y) = (255.0, 9.0);
        spec.lanes = lanes.to_vec();
        Op::AddSystemFromSpec { spec }
    };
    let mut session = unplaced(1, "256.41");
    for lanes in [&[1][..], &[1, 84]] {
        let refused = session.apply(near(lanes)).expect_err("a lane to 1");
        assert_eq!(
            refused.to_string(),
            "Can't read system 1: coordinate.x is not a number at byte 0."
        );
    }
    let added = round_trip_step(&mut session, "add", near(&[84]));
    let &id = added.touched.last().expect("the new system");
    let lanes = &session.graph().systems[&id].lanes;
    let ends: Vec<(u32, f64)> = lanes.iter().map(|lane| (lane.to, lane.length)).collect();
    assert_eq!(ends, [(84, 38.0)]);
}

/// An edit that would read an entry as gone is refused, and names the entry. One that has nothing
/// to do with it is not.
#[test]
fn an_edit_that_would_miss_an_entry_names_it() {
    let owner = |system, country| Op::SetSystemOwner { system, country };
    let to = |body, to| Op::MoveBodyToSystem { body, to, at: None };
    let (x, y, radius) = (256.0, 10.0, 40.0);
    let cloud = Op::AddNebula {
        x,
        y,
        radius,
        name: None,
    };
    let cases = [
        ("starbase_mgr", 24, owner(2, Some(0)), "starbase 24"),
        ("starbase_mgr", 19, owner(277, Some(0)), "starbase 19"),
        ("ships", 213, owner(2, Some(0)), "ship 213"),
        ("fleet", 42, owner(2, None), "fleet 42"),
        (
            "country",
            234_881_028,
            owner(2, Some(0)),
            "country 234881028",
        ),
        ("fleet", 42, to(9, 56), "fleet 42"),
        (
            "galactic_object",
            1,
            Op::DeleteSystem { system: 121 },
            "system 1",
        ),
        (
            "galactic_object",
            1,
            Op::IsolateSystem { system: 121 },
            "system 1",
        ),
        (
            "galactic_object",
            1,
            Op::RemoveLanes {
                from: 121,
                to: vec![1],
            },
            "system 1",
        ),
        (
            "galactic_object",
            1,
            Op::RemoveLanePairs {
                lanes: vec![(121, 1)],
            },
            "system 1",
        ),
        (
            "galactic_object",
            1,
            Op::SwapSystems {
                system: 121,
                with: 2,
            },
            "system 1",
        ),
    ];
    for (section, id, op, entry) in cases {
        let mut session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
            spoil(gamestate, section, id);
        });
        let refused = format!("Can't do this while part of the save can't be read: {entry}.");
        let checked = session.check_op(&op).map(|message| message.to_string());
        assert_eq!(checked.as_ref(), Some(&refused), "{op:?}");
        let batch = Op::Batch {
            description: Message::text("one edit"),
            ops: vec![op.clone()],
        };
        for op in [op, batch] {
            assert_eq!(session.apply(op).expect_err("refused").to_string(), refused);
        }
        let lane = Op::AddLane {
            a: 162,
            b: 573,
            bridge: false,
        };
        session.apply(lane).expect("a lane");
    }
    let mut session = clouded("x=-323.08", "x==-323.08");
    let refused = session.apply(cloud).expect_err("refused").to_string();
    assert_eq!(
        refused,
        "Can't do this while part of the save can't be read: nebula."
    );
    // The player's empire is shown in `meta` too.
    let mut session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        let player = section(gamestate, "player");
        let name = player.start + gamestate[player].find("name=").expect("a name");
        gamestate.insert_str(name, NONSENSE);
    });
    let (country, name) = (0, "Sgf Dominion".to_owned());
    let refused = session.apply(Op::RenameEmpire { country, name });
    assert_eq!(
        refused.expect_err("refused").to_string(),
        "Can't do this while part of the save can't be read: player."
    );
}

/// Two places that can't be read don't hold each other back: each is given a new one in turn, and
/// then nothing is held back.
#[test]
fn each_of_two_places_that_cant_be_read_is_given_a_new_one() {
    let (x, unread) = (position_x(121), "x=far\n");
    let mut session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        let system = "galactic_object";
        rewrite(gamestate, system, 1, "x=256.41\n", unread);
        rewrite(gamestate, system, 121, &format!("x={x}\n"), unread);
        let nebula = section(gamestate, "nebula");
        let at = nebula.start + gamestate[nebula].find("x=-323.08\n").expect("its centre");
        gamestate.replace_range(at.."x=-323.08\n".len() + at, unread);
    });
    let place = |system, x, y| Op::MoveSystem { system, x, y };
    let held = |session: &Session, op: &Op| session.check_op(op).map(|refused| refused.to_string());
    let other = place(84, 200.0, 40.0);
    let mut waits = |op: Op, entry: Option<&str>| {
        session.apply(op).expect("the repair");
        let refused = entry
            .map(|entry| format!("Can't do this while part of the save can't be read: {entry}."));
        assert_eq!(held(&session, &other), refused);
    };
    waits(place(121, 220.0, 25.0), Some("system 1"));
    waits(place(1, 256.0, 10.0), Some("nebula Yothmore Shroud"));
    let (index, x, y) = (0, -323.08, -4.46);
    waits(Op::MoveNebula { index, x, y }, None);
}

/// The edits of a belt read all of its system's.
#[test]
fn the_edits_of_a_belt_are_refused_while_its_radius_cant_be_read() {
    let mut session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        let (from, with) = ("inner_radius=230", "inner_radius=wide");
        rewrite(gamestate, "galactic_object", 2, from, with);
    });
    let refused = session.apply(Op::SetBeltRadius {
        system: 2,
        index: 0,
        radius: 200.0,
    });
    assert_eq!(
        refused.expect_err("refused").to_string(),
        "Can't read system 2: inner_radius is not a number at byte 806."
    );
    assert!(common::holds(&session, session.doc().original()));
}

/// What deleting a system says with something in it, or beside it, that can't be read, and what
/// the issues say then that they didn't before.
#[test]
fn deleting_a_system_near_something_unreadable_leaves_nothing_untold() {
    let mut out = String::new();
    for (section, id, system) in [
        ("galactic_object", 1, 121),
        ("country", 234_881_028, 2),
        ("starbase_mgr", 24, 2),
        ("fleet", 42, 2),
        ("ships", 213, 2),
        ("colony", 5, 5),
        ("pop_groups", 27, 5),
        ("leaders", 234_881_082, 86),
        ("planets", 360, 1),
        ("deposit", 334, 1),
        ("natural_wormholes", 1, 588),
        ("bypasses", 10, 588),
        ("megastructures", 1, 17),
        ("archaeological_sites", 0, 23),
        // One that has nothing to do with the system.
        ("country", 234_881_028, 1),
        ("natural_wormholes", 1, 1),
        ("colony", 5, 1),
    ] {
        let open = || {
            open_edited_sample(SAMPLE_4_6, |gamestate, _| {
                spoil(gamestate, section, id);
            })
        };
        write!(out, "{section} {id}, delete {system}: ").unwrap();
        deleted(&mut out, open(), system);
    }
    let without_a_place = unplaced(1, "256.41");
    write!(out, "position of 1, delete 1: ").unwrap();
    deleted(&mut out, without_a_place, 1);
    write!(out, "position of 1, delete 121: ").unwrap();
    deleted(&mut out, unplaced(1, "256.41"), 121);
    write!(out, "lane length of 1, delete 1: ").unwrap();
    deleted(&mut out, unmeasured(), 1);
    write!(out, "lane length of 1, delete 121: ").unwrap();
    deleted(&mut out, unmeasured(), 121);
    common::snapshot("near_unread_deletes", &out);
}

fn deleted(out: &mut String, mut session: Session, system: u32) {
    let before = session.validate();
    match session.clone().apply(Op::DeleteSystem { system }) {
        Err(refused) => writeln!(out, "refused: {refused}").unwrap(),
        Ok(_) => {
            let result = round_trip_step(&mut session, "delete", Op::DeleteSystem { system });
            writeln!(out, "{}", result.entry.description).unwrap();
            for issue in sgf_core::validate::added(&before, session.validate()) {
                writeln!(out, "  {:?} {}", issue.systems, issue.message).unwrap();
            }
        }
    }
}
