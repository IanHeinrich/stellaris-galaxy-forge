//! The nebula ops on the real sample save: the diff each one produces is snapshotted, and
//! the member list each one rewrites is checked against a reload of the saved file.

use std::collections::BTreeMap;

use sgf_core::ops::{Op, OpError, SystemMove};
use sgf_core::session::Session;
use sgf_core::validate::IssueCode;

use crate::common;
use common::clouds::{ambient_objects, system_of};
use common::diff::section_report;
use common::edit::system_text;
use common::{NEBULA_0_CENTRE, current, open, reprojected, text};

/// What `line` gives `key` in quotes.
fn quoted<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let value = line.trim_start().strip_prefix(key)?.strip_prefix("=\"")?;
    value.strip_suffix('"')
}

/// The modifiers on each system of `ids`, and then the types of its ambient objects.
fn dress(session: &Session, ids: &[u32]) -> BTreeMap<u32, [Vec<String>; 2]> {
    let text = text(session);
    let objects = ambient_objects(&text);
    let worn = |id: u32| {
        let system = system_text(session, id);
        let modifiers = system.lines().filter_map(|line| quoted(line, "modifier"));
        let held = objects.values().filter(|row| system_of(row) == id);
        let types = held.flat_map(|row| row.lines().filter_map(|line| quoted(line, "data")));
        let owned = |names: Vec<&str>| names.into_iter().map(str::to_owned).collect();
        [owned(modifiers.collect()), owned(types.collect())]
    };
    ids.iter().map(|&id| (id, worn(id))).collect()
}

#[test]
fn move_system_108_out_of_its_nebula_removes_the_member_line() {
    let mut session = open();
    let system = &session.graph().systems[&108];
    assert_eq!(system.nebula, Some(0));
    let (x, y) = (system.x, system.y);
    let members = session.graph().nebulae[0].systems.clone();
    let result = session
        .apply(Op::MoveSystem {
            system: 108,
            x: 200.0,
            y: -50.0,
        })
        .unwrap();
    assert_eq!(session.graph().systems[&108].nebula, None);
    assert!(!session.graph().nebulae[0].systems.contains(&108));
    common::snapshot(
        "move_system_108_out_of_nebula",
        &section_report(&session, &result, "nebula"),
    );

    session.undo().unwrap().expect("undo");
    assert_eq!(current(&session), session.doc().original());
    assert_eq!(session.graph().systems[&108].nebula, Some(0));
    assert_eq!(session.graph().nebulae[0].systems, members);

    // Moved back rather than undone, it joins the nebula again.
    session.redo().unwrap().expect("redo");
    session.apply(Op::MoveSystem { system: 108, x, y }).unwrap();
    assert_eq!(session.graph().systems[&108].nebula, Some(0));
    assert_eq!(session.graph().nebulae[0].systems, members);
}

#[test]
fn move_system_455_into_a_nebula_adds_the_member_line() {
    let mut session = open();
    let system = &session.graph().systems[&455];
    assert_eq!(system.nebula, None);
    let (old_x, old_y) = (system.x, system.y);
    let (x, y) = NEBULA_0_CENTRE;
    let result = session.apply(Op::MoveSystem { system: 455, x, y }).unwrap();
    assert_eq!(session.graph().systems[&455].nebula, Some(0));
    assert_eq!(
        session.graph().nebulae[0].systems,
        [108, 140, 164, 181, 348, 438, 455, 463, 623]
    );
    common::snapshot(
        "move_system_455_into_nebula",
        &section_report(&session, &result, "nebula"),
    );

    session
        .apply(Op::MoveSystem {
            system: 455,
            x: old_x,
            y: old_y,
        })
        .unwrap();
    assert_eq!(current(&session), session.doc().original());
    assert_eq!(session.graph().systems[&455].nebula, None);
}

#[test]
fn move_systems_across_a_nebula_boundary_names_each_change() {
    let mut session = open();
    let (x, y) = NEBULA_0_CENTRE;
    let result = session
        .apply(Op::MoveSystems {
            moves: vec![
                SystemMove {
                    system: 455,
                    x,
                    y: y + 1.0,
                },
                SystemMove {
                    system: 108,
                    x: 200.0,
                    y: -50.0,
                },
            ],
        })
        .unwrap();
    assert_eq!(session.graph().systems[&108].nebula, None);
    assert_eq!(session.graph().systems[&455].nebula, Some(0));
    assert_eq!(session.graph().systems, reprojected(&session).systems);
    common::snapshot(
        "move_systems_108_out_and_455_into_nebula",
        &section_report(&session, &result, "nebula"),
    );

    session.undo().unwrap().expect("undo");
    assert_eq!(current(&session), session.doc().original());
}

/// One system's id, position and the length of every lane it lists.
type Placement = (u32, f64, f64, Vec<(u32, f64)>);

/// Every system's position and lane lengths, ascending: what a nebula move must leave
/// exactly as it found it.
fn placements(session: &Session) -> Vec<Placement> {
    let mut out: Vec<Placement> = session
        .graph()
        .systems
        .values()
        .map(|s| {
            (
                s.id,
                s.x,
                s.y,
                s.lanes.iter().map(|l| (l.to, l.length)).collect(),
            )
        })
        .collect();
    out.sort_by_key(|(id, ..)| *id);
    out
}

/// Nebula 0 nudged north-east: its trailing edge lets systems go and its leading edge
/// takes others in, while every system stays where it is.
const NEBULA_0_MOVED_TO: (f64, f64) = (76.15, -126.85);

#[test]
fn move_nebula_0_moves_the_cloud_alone_and_rewrites_its_member_list() {
    let mut session = open();
    let before = session.graph().nebulae[0].clone();
    let placed = placements(&session);
    let (x, y) = NEBULA_0_MOVED_TO;

    let result = session.apply(Op::MoveNebula { index: 0, x, y }).unwrap();

    let after = &session.graph().nebulae[0];
    assert_eq!((after.x, after.y), (x, y));
    assert_eq!(after.radius, before.radius);
    assert_eq!(
        placements(&session),
        placed,
        "a nebula move leaves every system and lane length alone"
    );

    let dropped: Vec<u32> = (before.systems.iter())
        .copied()
        .filter(|id| !after.systems.contains(id))
        .collect();
    let gained: Vec<u32> = (after.systems.iter())
        .copied()
        .filter(|id| !before.systems.contains(id))
        .collect();
    println!(
        "nebula 0 covered {} systems, now {}: dropped {dropped:?}, gained {gained:?}",
        before.systems.len(),
        after.systems.len()
    );
    assert!(!dropped.is_empty(), "the move drops no member");
    assert!(!gained.is_empty(), "the move gains no member");
    for &id in &dropped {
        assert_ne!(session.graph().systems[&id].nebula, Some(0), "system {id}");
        assert!(result.touched.contains(&id), "system {id} touched");
    }
    for &id in &gained {
        assert_eq!(session.graph().systems[&id].nebula, Some(0), "system {id}");
        assert!(result.touched.contains(&id), "system {id} touched");
    }
    let fresh = reprojected(&session);
    assert_eq!(session.graph().systems, fresh.systems);
    assert_eq!(session.graph().nebulae, fresh.nebulae);
    assert!(
        result
            .issues
            .iter()
            .all(|i| i.code != IssueCode::NebulaMembership),
        "{:?}",
        result.issues
    );
    common::snapshot(
        "move_nebula_0",
        &section_report(&session, &result, "nebula"),
    );

    session.undo().unwrap().expect("undo");
    assert_eq!(current(&session), session.doc().original());
    assert_eq!(session.graph().nebulae[0], before);

    session.redo().unwrap().expect("redo");
    session
        .apply(Op::MoveNebula {
            index: 0,
            x: before.x,
            y: before.y,
        })
        .unwrap();
    assert_eq!(session.graph().nebulae[0].systems, before.systems);
    assert_eq!(placements(&session), placed);
}

/// The systems of nebula 0 that wear other modifiers and clouds once it has left and come back.
const AS_CALM_ONES: &str = r#"108: ["nebula_cloaking"] ["nebula_4"] -> ["nebula_cloaking"] ["nebula_1"]
164: ["nebula_cloaking"] ["nebula_4"] -> ["nebula_cloaking"] ["nebula_3"]
181: ["nebula_cloaking", "turbulent_nebula"] ["turbulent_nebula_2"] -> ["nebula_cloaking"] ["nebula_1"]
348: ["nebula_cloaking", "turbulent_nebula"] ["turbulent_nebula_2"] -> ["nebula_cloaking"] ["nebula_1"]
438: ["nebula_cloaking"] ["rare_nebula_2"] -> ["nebula_cloaking"] ["nebula_1"]
463: ["nebula_cloaking"] ["rare_nebula_2"] -> ["nebula_cloaking"] ["nebula_1"]
"#;

/// A system that joins a nebula joins it calm, under a cloud of its star's first calm type, so
/// moving a nebula off its systems and back, or adding it again, leaves two of its eight
/// systems without their turbulence and six under another cloud.
#[test]
fn a_nebula_brought_back_dresses_its_systems_as_calm_ones() {
    let opened = open();
    let nebula = opened.graph().nebulae[0].clone();
    let (x, y) = (nebula.x, nebula.y);
    let before = dress(&opened, &nebula.systems);
    let away = Op::MoveNebula {
        index: 0,
        x: 0.0,
        y: 0.0,
    };
    let add = Op::AddNebula {
        x,
        y,
        radius: nebula.radius,
        name: Some(nebula.name.key.clone()),
    };
    for (index, taken_back) in [
        (0, [away, Op::MoveNebula { index: 0, x, y }]),
        (
            opened.graph().nebulae.len() - 1,
            [Op::RemoveNebula { index: 0 }, add],
        ),
    ] {
        let mut session = opened.clone();
        for op in taken_back {
            session.apply(op).expect("the edit");
        }
        assert_eq!(session.graph().nebulae[index].systems, nebula.systems);
        let mut changed = String::new();
        for (id, [modifiers, objects]) in dress(&session, &nebula.systems) {
            let [had, held] = &before[&id];
            if (had, held) != (&modifiers, &objects) {
                changed += &format!("{id}: {had:?} {held:?} -> {modifiers:?} {objects:?}\n");
            }
        }
        assert_eq!(changed, AS_CALM_ONES);
    }
}

#[test]
fn growing_a_radius_takes_systems_in_and_shrinking_lets_them_go() {
    let mut session = open();
    let grown = session
        .apply(Op::SetNebulaRadius {
            index: 0,
            radius: 45.0,
        })
        .unwrap();
    assert_eq!(session.graph().nebulae[0].radius, 45.0);
    assert_eq!(
        session.graph().nebulae[0].systems,
        [
            108, 136, 140, 164, 166, 181, 348, 438, 455, 463, 484, 500, 577, 623, 753
        ]
    );
    assert_eq!(session.graph().systems[&455].nebula, Some(0));
    common::snapshot(
        "set_nebula_radius_45",
        &section_report(&session, &grown, "nebula"),
    );

    let mut session = open();
    let shrunk = session
        .apply(Op::SetNebulaRadius {
            index: 0,
            radius: 15.0,
        })
        .unwrap();
    assert_eq!(session.graph().nebulae[0].systems, [438, 623]);
    assert_eq!(session.graph().systems[&108].nebula, None);
    common::snapshot(
        "set_nebula_radius_15",
        &section_report(&session, &shrunk, "nebula"),
    );

    session.undo().unwrap().expect("undo");
    assert_eq!(current(&session), session.doc().original());
    let members = session.graph().nebulae[0].systems.clone();

    session.redo().unwrap().expect("redo");
    session
        .apply(Op::SetNebulaRadius {
            index: 0,
            radius: 30.0,
        })
        .unwrap();
    assert_eq!(session.graph().nebulae[0].systems, members);
}

#[test]
fn renaming_a_nebula_to_free_text_writes_a_literal_the_game_shows_as_typed() {
    let mut session = open();
    let before = session.graph().nebulae[0].clone();
    let result = session
        .apply(Op::RenameNebula {
            index: 0,
            name: "Sea of Ghosts".to_owned(),
        })
        .unwrap();

    let after = &session.graph().nebulae[0];
    assert_eq!(after.name.key, "Sea of Ghosts");
    assert!(after.name.literal, "free text is shown as written");
    // The map's label and the inspector's field are the same words, which they are not
    // while a name the user typed is left standing as a localisation key.
    assert_eq!(after.display_name(), after.name.key);
    assert_eq!(after.systems, before.systems);
    assert_eq!(session.graph().nebulae, reprojected(&session).nebulae);
    assert_eq!(
        result.inverse,
        Op::RenameNebula {
            index: 0,
            name: before.name.key.clone(),
        }
    );
    common::snapshot(
        "set_nebula_name",
        &section_report(&session, &result, "nebula"),
    );

    // The old name is a key again, so the literal line goes with the typed one.
    session
        .apply(Op::RenameNebula {
            index: 0,
            name: before.name.key.clone(),
        })
        .unwrap();
    assert_eq!(current(&session), session.doc().original());
    assert_eq!(session.graph().nebulae[0], before);
}

#[test]
fn renaming_a_nebula_to_a_key_writes_the_key_alone_and_drops_a_literal() {
    let mut session = open();
    session
        .apply(Op::RenameNebula {
            index: 0,
            name: "Sea of Ghosts".to_owned(),
        })
        .unwrap();
    let result = session
        .apply(Op::RenameNebula {
            index: 0,
            name: "NAME_N_Maw".to_owned(),
        })
        .unwrap();

    let after = &session.graph().nebulae[0];
    assert_eq!(after.name.key, "NAME_N_Maw");
    assert!(!after.name.literal, "a key is looked up, not shown");
    assert_eq!(after.display_name(), "N Maw");
    assert_eq!(session.graph().nebulae, reprojected(&session).nebulae);
    common::snapshot(
        "set_nebula_name_key",
        &section_report(&session, &result, "nebula"),
    );
}

#[test]
fn renaming_a_nebula_refuses_an_empty_name_an_unquotable_one_and_an_unknown_index() {
    let mut session = open();
    assert!(matches!(
        session.apply(Op::RenameNebula {
            index: 0,
            name: String::new(),
        }),
        Err(OpError::EmptyText {
            what: "errors.what.name"
        })
    ));
    assert!(matches!(
        session.apply(Op::RenameNebula {
            index: 0,
            name: "a \"quoted\" name".to_owned(),
        }),
        Err(OpError::InvalidText {
            what: "errors.what.name",
            ..
        })
    ));
    assert!(matches!(
        session.apply(Op::RenameNebula {
            index: 99,
            name: "Nowhere".to_owned(),
        }),
        Err(OpError::UnknownNebula(99))
    ));
    assert_eq!(current(&session), session.doc().original());
}

#[test]
fn the_nebula_ops_refuse_an_impossible_radius_or_index() {
    let mut session = open();
    for radius in [0.0, -10.0, 2000.0] {
        let error = session
            .apply(Op::SetNebulaRadius { index: 0, radius })
            .expect_err("refused");
        assert!(
            matches!(error, OpError::InvalidRadius { .. }),
            "{radius}: {error:?}"
        );
        let error = session
            .apply(Op::AddNebula {
                x: 0.0,
                y: 0.0,
                radius,
                name: None,
            })
            .expect_err("refused");
        assert!(
            matches!(error, OpError::InvalidRadius { .. }),
            "{radius}: {error:?}"
        );
    }
    assert_eq!(
        session
            .apply(Op::SetNebulaRadius {
                index: 0,
                radius: 0.0,
            })
            .unwrap_err()
            .to_string(),
        "radius 0 is invalid: a nebula's radius must be greater than zero"
    );
    assert_eq!(
        session
            .apply(Op::SetNebulaRadius {
                index: 0,
                radius: 2000.0,
            })
            .unwrap_err()
            .to_string(),
        "radius 2000 is invalid: a nebula's radius may not exceed 1000"
    );
    for op in [
        Op::RemoveNebula { index: 99 },
        Op::SetNebulaRadius {
            index: 99,
            radius: 30.0,
        },
    ] {
        let name = op.name();
        let error = session.apply(op).expect_err("refused");
        assert!(
            matches!(error, OpError::UnknownNebula(99)),
            "{name}: {error:?}"
        );
    }
    assert!(matches!(
        session.apply(Op::AddNebula {
            x: f64::NAN,
            y: 0.0,
            radius: 30.0,
            name: None,
        }),
        Err(OpError::NotFinite)
    ));
    assert!(matches!(
        session.apply(Op::AddNebula {
            x: 0.0,
            y: 0.0,
            radius: 30.0,
            name: Some("a \"quoted\" name".to_owned()),
        }),
        Err(OpError::InvalidText {
            what: "errors.what.name",
            ..
        })
    ));
    assert_eq!(current(&session), session.doc().original());
}

#[test]
fn move_nebula_refuses_an_unknown_index() {
    let mut session = open();
    assert!(matches!(
        session.apply(Op::MoveNebula {
            index: 99,
            x: 0.0,
            y: 0.0,
        }),
        Err(OpError::UnknownNebula(99))
    ));
    assert_eq!(current(&session), session.doc().original());
}
