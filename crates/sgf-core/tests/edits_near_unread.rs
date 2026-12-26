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
            "Elgerot #1 has a damaged position. Move it to a new place first."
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
    let cases = [
        ("starbase_mgr", 24, owner(2, Some(0)), "Starbase #24"),
        ("starbase_mgr", 19, owner(277, Some(0)), "Starbase #19"),
        ("ships", 213, owner(2, Some(0)), "TJell Corsairs #213"),
        ("fleet", 42, owner(2, None), "TJell Corsairs #42"),
        (
            "country",
            234_881_028,
            owner(2, Some(0)),
            "Empire #234881028",
        ),
        ("fleet", 42, to(9, 56), "TJell Corsairs #42"),
        (
            "galactic_object",
            1,
            Op::DeleteSystem { system: 121 },
            "Elgerot #1",
        ),
        (
            "galactic_object",
            1,
            Op::IsolateSystem { system: 121 },
            "Elgerot #1",
        ),
        (
            "galactic_object",
            1,
            Op::RemoveLanes {
                from: 121,
                to: vec![1],
            },
            "Elgerot #1",
        ),
        (
            "galactic_object",
            1,
            Op::RemoveLanePairs {
                lanes: vec![(121, 1)],
            },
            "Elgerot #1",
        ),
        (
            "galactic_object",
            1,
            Op::SwapSystems {
                system: 121,
                with: 2,
            },
            "Elgerot #1",
        ),
    ];
    for (section, id, op, entry) in cases {
        let mut session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
            spoil(gamestate, section, id);
        });
        let refused = damaged(entry);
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
        damaged("The list of players")
    );
}

/// The refusal of an edit that `entry` holds back.
fn damaged(entry: &str) -> String {
    format!("{entry} is damaged, so this can't be done. See Issues.")
}

/// What `op` is refused with on the sample with `spoil` done to it.
fn refusal(op: &Op, spoil: impl Fn(&mut String)) -> Option<String> {
    let mut session = open_edited_sample(SAMPLE_4_6, |gamestate, _| spoil(gamestate));
    Some(session.apply(op.clone()).err()?.to_string())
}

/// System 1's lane to 84 no longer says where it goes, and system 84's still does.
#[test]
fn an_edit_that_takes_lanes_off_a_system_needs_each_of_them_read() {
    let isolate = |system| Op::IsolateSystem { system };
    let held = [
        isolate(1),
        isolate(84),
        Op::IsolateSystems { systems: vec![84] },
        Op::DeleteSystem { system: 84 },
        Op::RemoveLane { a: 1, b: 100 },
        Op::RemoveLanePairs {
            lanes: vec![(84, 1)],
        },
        Op::NormaliseLaneLengths { systems: vec![84] },
        Op::MoveSystem {
            system: 1,
            x: 250.0,
            y: 10.0,
        },
        Op::SwapSystems {
            system: 1,
            with: 162,
        },
    ];
    let spoil = |gamestate: &mut String| {
        rewrite(gamestate, "galactic_object", 1, "to=84\n", "to=8x4\n");
    };
    for op in held {
        let refused = refusal(&op, spoil);
        assert_eq!(refused, Some(damaged("Elgerot #1")), "{op:?}");
    }
    let lane = Op::AddLane {
        a: 1,
        b: 162,
        bridge: false,
    };
    for op in [lane, isolate(162)] {
        assert_eq!(refusal(&op, spoil), None, "{op:?}");
    }
}

/// A planet or a cloud that can't be read holds back the moves of its own system and the edits
/// that take that system into or out of a nebula, and no others.
#[test]
fn an_unreadable_planet_or_cloud_holds_back_its_own_system() {
    let gamestate = String::from_utf8(current(&open_4_6())).expect("utf-8");
    let first = |key: &str| {
        let text = &gamestate[common::damage::row(&gamestate, "galactic_object", 166)];
        let line = text.split(key).nth(1).expect("the key");
        let digits = line.trim_start_matches(|c: char| !c.is_ascii_digit());
        let id = digits.split(|c: char| !c.is_ascii_digit()).next();
        id.expect("an id").parse::<u32>().expect("an id")
    };
    let (star, cloud) = (first("\tplanet="), first("\tambient_object="));
    let away = |system, x| Op::MoveSystem { system, x, y: 0.0 };
    let shrink = Op::SetNebulaRadius {
        index: 0,
        radius: 5.0,
    };
    for (section, id, name) in [
        ("planets", star, "Iresta"),
        ("ambient_object", cloud, "Space object"),
    ] {
        let spoil = |gamestate: &mut String| spoil(gamestate, section, id);
        let refused = damaged(&format!("{name} #{id}"));
        for op in [away(166, -200.0), shrink.clone()] {
            assert_eq!(refusal(&op, spoil).as_ref(), Some(&refused), "{op:?}");
        }
        let swap = Op::SwapSystems { system: 1, with: 2 };
        let turn = Op::RotateSystems {
            systems: vec![1, 121],
            pivot: (0.0, 0.0),
            degrees: 90.0,
            nebulae: false,
        };
        for op in [away(1, 250.0), swap, turn] {
            assert_eq!(refusal(&op, spoil), None, "{op:?}");
        }
    }
}

/// Whose anomaly an added one is depends on whether the player has surveyed the planet.
/// Planet 747 writes no `binary_flags` of its own until it is surveyed.
#[test]
fn a_survey_is_marked_as_the_version_does_while_no_other_planet_can_be_read() {
    let mut session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        let planets = section(gamestate, "planets");
        let spoilt = gamestate[planets.clone()].replace("\tbinary_flags=", "\t=binary_flags=");
        gamestate.replace_range(planets, &spoilt);
    });
    let before = current(&session);
    let survey = Op::SetSurveyed {
        country: 1,
        body: 747,
        surveyed: true,
    };
    session.apply(survey).expect("the body is surveyed");
    let after = current(&session);
    let count = |text: &[u8], line: &str| {
        let lines = text.split(|&byte| byte == b'\n');
        lines.filter(|l| l.trim_ascii() == line.as_bytes()).count()
    };
    let added = |line: &str| count(&after, line) - count(&before, line);
    assert_eq!((added("binary_flags=68"), added("surveyed=yes")), (1, 0));
}

#[test]
fn an_anomaly_is_added_once_the_save_says_who_plays() {
    let anomaly = Op::AddAnomaly {
        body: 360,
        category: "asteroid_uninhabitable_category".to_owned(),
    };
    let refused = refusal(&anomaly, |gamestate| {
        let player = section(gamestate, "player");
        let at = player.start + gamestate[player].find("country=").expect("a country");
        gamestate.insert(at + "country".len(), '=');
    });
    assert_eq!(refused, Some(damaged("The list of players")));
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
    let mut waits = |op: Op, refused: Option<&str>| {
        session.apply(op).expect("the repair");
        assert_eq!(held(&session, &other).as_deref(), refused);
    };
    let first = "Elgerot #1 has a damaged position. Move it to a new place first.";
    waits(place(121, 220.0, 25.0), Some(first));
    waits(place(1, 256.0, 10.0), None);
    let (index, x, y) = (0, -323.08, -4.46);
    waits(Op::MoveNebula { index, x, y }, None);
}

/// A system that can't be read holds back an edit of one it has a lane with, and no other. A nebula
/// that can't be read holds back no move, not even of a system it lists.
#[test]
fn a_damaged_system_or_nebula_holds_back_only_what_touches_it() {
    let place = |system, x, y| Op::MoveSystem { system, x, y };
    let turn = |system| Op::RotateSystems {
        systems: vec![system],
        pivot: (0.0, 0.0),
        degrees: 90.0,
        nebulae: false,
    };
    let isolate = |system| Op::IsolateSystem { system };
    let swap = |system, with| Op::SwapSystems { system, with };
    let resize = Op::SetNebulaRadius {
        index: 0,
        radius: 10.0,
    };
    let system = |gamestate: &mut String| spoil(gamestate, "galactic_object", 1);
    for op in [
        place(121, 220.0, 25.0),
        Op::MoveSystems {
            moves: vec![moved(162, 200.0, 0.0), moved(121, 220.0, 25.0)],
        },
        turn(121),
        isolate(121),
        swap(162, 121),
    ] {
        assert_eq!(refusal(&op, system), Some(damaged("Elgerot #1")), "{op:?}");
    }
    let cloud = Op::AddNebula {
        x: 0.0,
        y: 200.0,
        radius: 20.0,
        name: None,
    };
    let over = Op::MoveNebula {
        index: 0,
        x: -320.0,
        y: 0.0,
    };
    for op in [
        place(162, 200.0, 0.0),
        turn(162),
        isolate(162),
        swap(162, 573),
        resize,
        cloud.clone(),
        over,
    ] {
        assert_eq!(refusal(&op, system), None, "{op:?}");
    }

    let nebula = |gamestate: &mut String| {
        let nebula = section(gamestate, "nebula");
        let at = nebula.start + gamestate[nebula].find("radius=30").expect("its radius");
        gamestate.replace_range(at..at + "radius=30".len(), "radius=");
    };
    for op in [
        place(166, -200.0, 0.0),
        turn(166),
        isolate(166),
        swap(166, 162),
        cloud,
    ] {
        assert_eq!(refusal(&op, nebula), None, "{op:?}");
    }
    // The hull of these holds the galaxy's centre, where a nebula without one seems to stand.
    let whole = open_4_6();
    let every = Op::RotateSystems {
        systems: whole.graph().systems.keys().copied().collect(),
        pivot: (0.0, 0.0),
        degrees: 90.0,
        nebulae: true,
    };
    assert_eq!(refusal(&every, nebula), None);
    let gone = Op::RemoveNebula { index: 1 };
    let refused = refusal(&gone, nebula);
    assert_eq!(refused, Some(damaged("Yothmore Shroud")));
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
