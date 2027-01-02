//! Rolling many systems for a save together, as a shape adds them: one name draw so no two
//! share a name, each around the star class asked, and the op that adds them all to the 4.5
//! sample save.

use crate::common;

use std::collections::{BTreeSet, HashSet};

use sgf_core::ops::{BULK_ADD_CAP, LaneEnd, Op, OpError, SPAWN_BUFFER, SystemSpec};
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::generate::{
    ForSaveError, PickAt, SystemAsk, SystemPick, for_save_many, joined_op, star_classes, systems_op,
};

use common::INSTALL;
use common::prepare::current;

#[test]
fn a_shape_of_systems_takes_distinct_names_none_the_save_holds_and_the_classes_asked() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = common::open_4_5();
    let classes = star_classes(gd);
    let asks: Vec<SystemAsk> = free_spots(&session, BULK_ADD_CAP)
        .into_iter()
        .zip(classes.iter().cycle())
        .map(|((x, y), class)| ask(x, y, class))
        .collect();

    let specs = many(gd, &session, 7, &asks).expect("a system per ask");

    assert_eq!(specs.len(), BULK_ADD_CAP);
    let held: HashSet<&str> = session
        .graph()
        .systems
        .values()
        .map(|system| system.name.key.as_str())
        .collect();
    let names: HashSet<&str> = specs.iter().map(|spec| spec.name.as_str()).collect();
    assert_eq!(names.len(), specs.len(), "no two share a name");
    assert!(names.is_disjoint(&held), "{:?}", names.intersection(&held));
    for (spec, ask) in specs.iter().zip(&asks) {
        assert_eq!(spec.star_class, class_of(ask));
        assert_eq!((spec.x, spec.y), (ask.x, ask.y));
    }
    assert_eq!(
        many(gd, &session, 7, &asks).expect("again"),
        specs,
        "the same seed gives the same systems"
    );
    assert_ne!(many(gd, &session, 8, &asks).expect("another seed"), specs);
}

#[test]
fn black_holes_rolled_together_take_distinct_black_hole_names() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = common::open_4_5();
    let class = black_hole(gd);
    let asks: Vec<SystemAsk> = free_spots(&session, 12)
        .into_iter()
        .map(|(x, y)| ask(x, y, &class))
        .collect();

    let specs = many(gd, &session, 3, &asks).expect("a black hole per ask");

    let names: HashSet<&str> = specs.iter().map(|spec| spec.name.as_str()).collect();
    assert_eq!(names.len(), specs.len(), "{names:?}");
    for spec in &specs {
        assert!(
            gd.galaxy.black_hole_names.contains(&spec.name),
            "{}",
            spec.name
        );
        assert!(
            session
                .graph()
                .systems
                .values()
                .all(|s| s.name.key != spec.name)
        );
    }
}

#[test]
fn a_shape_is_added_to_a_save_in_one_step_and_reopens_with_its_findings() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let mut session = common::open_4_5();
    let before = findings(&session);
    let systems = session.graph().systems.len();
    let classes = star_classes(gd);
    let asks: Vec<SystemAsk> = free_spots(&session, BULK_ADD_CAP)
        .into_iter()
        .zip(classes.iter().cycle())
        .map(|((x, y), class)| ask(x, y, class))
        .collect();
    let held = *session.graph().systems.keys().min().expect("a system");
    let lanes: Vec<(LaneEnd, LaneEnd)> =
        std::iter::once((LaneEnd::Held { system: held }, LaneEnd::New { index: 0 }))
            .chain(
                (1..)
                    .take(BULK_ADD_CAP - 1)
                    .map(|index| (LaneEnd::New { index: index - 1 }, LaneEnd::New { index })),
            )
            .collect();

    let op = systems_op(
        gd,
        &session,
        11,
        &asks,
        &lanes,
        sgf_core::message::Message::new("ops.added").arg("what", "a shape"),
    )
    .expect("the shape's op");
    session.apply(op).expect("the save takes the shape");

    assert_eq!(session.history().undo.len(), 1, "one step");
    let added: Vec<_> = session
        .graph()
        .systems
        .values()
        .filter(|system| system.added)
        .collect();
    assert_eq!(added.len(), BULK_ADD_CAP);
    assert_eq!(session.graph().systems.len(), systems + BULK_ADD_CAP);
    let asked: BTreeSet<(i64, i64, &str)> = asks
        .iter()
        .map(|a| (a.x as i64, a.y as i64, class_of(a)))
        .collect();
    let placed: BTreeSet<(i64, i64, &str)> = added
        .iter()
        .map(|s| (s.x as i64, s.y as i64, s.star_class.as_str()))
        .collect();
    assert_eq!(placed, asked);

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shape.sav");
    session.save_as(&path).expect("save");
    let reopened = Session::open(&path).expect("reopen");
    assert_eq!(reopened.graph().systems.len(), systems + BULK_ADD_CAP);
    assert_eq!(findings(&reopened), before);
}

#[test]
fn systems_of_every_pick_go_in_together_the_first_as_the_window_showed_it() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let mut session = common::open_4_5();
    let picks = [
        SystemPick::Random,
        SystemPick::Class {
            star_class: star_classes(gd)[0].clone(),
        },
        SystemPick::Stars {
            count: 2.try_into().expect("a count of stars"),
        },
    ];
    let asks: Vec<SystemAsk> = free_spots(&session, 3)
        .into_iter()
        .zip(picks.clone())
        .map(|((x, y), pick)| SystemAsk { x, y, pick })
        .collect();
    let at = (asks[0].x, asks[0].y);
    let alone = joined_op(
        gd,
        &session,
        7,
        at,
        &picks[0].clone().for_add().expect("a pick"),
        false,
        &[],
    )
    .expect("the one system's op");

    let op = systems_op(
        gd,
        &session,
        7,
        &asks,
        &[],
        sgf_core::message::Message::new("ops.added").arg("what", "3 systems"),
    )
    .expect("the systems' op");

    let specs = specs_in(&op);
    assert_eq!(specs.len(), 3);
    assert_eq!(specs[0], specs_in(&alone)[0]);
    let names: HashSet<&str> = specs.iter().map(|spec| spec.name.as_str()).collect();
    assert_eq!(names.len(), 3, "{names:?}");
    assert_eq!(specs[1].star_class, class_of(&asks[1]));

    session.apply(op).expect("the save takes them");
    assert_ne!(current(&session), session.doc().original());
    session.undo().expect("undo").expect("the add");
    assert_eq!(current(&session), session.doc().original());
}

#[test]
fn a_shape_with_two_systems_on_one_point_is_refused_and_the_save_is_untouched() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = common::open_4_5();
    let (x, y) = free_spots(&session, 1)[0];
    let class = &star_classes(gd)[0];
    let asks = [ask(x, y, class), ask(x, y, class)];

    let refused = systems_op(
        gd,
        &session,
        1,
        &asks,
        &[],
        sgf_core::message::Message::new("ops.added").arg("what", "a shape"),
    );

    assert!(
        matches!(
            refused,
            Err(ForSaveError::Refused(OpError::SamePoint { .. }))
        ),
        "{refused:?}"
    );
    assert!(session.history().undo.is_empty());
    assert!(session.graph().systems.values().all(|system| !system.added));
}

#[test]
fn more_asks_than_the_cap_are_refused_before_any_is_rolled() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = common::open_4_5();
    let class = &star_classes(gd)[0];
    let asks = vec![ask(0.0, 0.0, class); BULK_ADD_CAP + 1];

    let refused = systems_op(
        gd,
        &session,
        1,
        &asks,
        &[],
        sgf_core::message::Message::new("ops.added").arg("what", "a shape"),
    );

    assert!(
        matches!(
            refused,
            Err(ForSaveError::Refused(OpError::TooManySystems { count, cap }))
                if count == BULK_ADD_CAP + 1 && cap == BULK_ADD_CAP
        ),
        "{refused:?}"
    );
}

/// A hex lattice off a whole-number centre, laid as the Shape tool lays a grid at its least
/// spacing: the spawn buffer plus the most that rounding to five decimals takes off a
/// distance, then rounded as the app sends it.
#[test]
fn a_hex_lattice_at_the_spawn_buffer_off_a_whole_number_centre_is_added() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let mut session = common::open_4_5();
    let graph = session.graph();
    let reach = 2.0 * SPAWN_BUFFER + SPAWN_BUFFER * 1.5;
    let (cx, cy) = free_spots(&session, 400)
        .into_iter()
        .map(|(x, y)| (x + 3.3, y + 7.7))
        .find(|&(x, y)| {
            x.hypot(y) + reach < graph.galaxy_radius
                && graph
                    .systems
                    .values()
                    .all(|s| (s.x - x).hypot(s.y - y) > reach)
        })
        .expect("a clear patch");
    let spacing = SPAWN_BUFFER + 2e-5;
    let class = &star_classes(gd)[0];
    let asks: Vec<SystemAsk> = (-2i32..=2)
        .flat_map(|j| (-2i32..=2).map(move |i| (i, j)))
        .filter(|&(i, j)| (i + j).abs() <= 2)
        .map(|(i, j)| {
            let x = cx + spacing * (f64::from(i) + f64::from(j) / 2.0);
            let y = cy + spacing * f64::from(j) * 3f64.sqrt() / 2.0;
            ask(
                sgf_core::emit::rounded(x),
                sgf_core::emit::rounded(y),
                class,
            )
        })
        .collect();
    assert_eq!(asks.len(), 19);

    let op = systems_op(
        gd,
        &session,
        5,
        &asks,
        &[],
        sgf_core::message::Message::new("ops.added").arg("what", "a shape"),
    )
    .expect("the lattice's op");
    session.apply(op).expect("the save takes the lattice");

    let added = session.graph().systems.values().filter(|s| s.added).count();
    assert_eq!(added, 19);
}

/// The spec of each system `op` adds, in order.
fn specs_in(op: &Op) -> Vec<&SystemSpec> {
    match op {
        Op::Batch { ops, .. } => ops.iter().flat_map(specs_in).collect(),
        Op::AddSystemFromSpec { spec, .. } => vec![spec],
        _ => Vec::new(),
    }
}

/// The specs [`for_save_many`] rolls for `asks`, each around its star class.
fn many(
    gd: &GameData,
    session: &Session,
    seed: u64,
    asks: &[SystemAsk],
) -> Result<Vec<SystemSpec>, ForSaveError> {
    let asks: Vec<PickAt> = asks
        .iter()
        .cloned()
        .map(PickAt::try_from)
        .collect::<Result<_, _>>()?;
    let adds = for_save_many(gd, session, seed, &asks)?;
    Ok(adds.into_iter().map(|add| add.spec).collect())
}

fn ask(x: f64, y: f64, class: &str) -> SystemAsk {
    SystemAsk {
        x,
        y,
        pick: SystemPick::Class {
            star_class: class.to_owned(),
        },
    }
}

/// The star class [`ask`] asked `ask` to be rolled around.
fn class_of(ask: &SystemAsk) -> &str {
    match &ask.pick {
        SystemPick::Class { star_class } => star_class,
        other => panic!("no star class in {other:?}"),
    }
}

/// The install's star class the game names from its black hole names.
fn black_hole(gd: &GameData) -> String {
    gd.bodies
        .star_classes
        .iter()
        .find(|class| class.class == "black_hole")
        .map(|class| class.key.clone())
        .expect("a black hole class")
}

/// `n` whole-number points inside `session`'s galaxy, each more than the spawn buffer from
/// every system and from each other.
fn free_spots(session: &Session, n: usize) -> Vec<(f64, f64)> {
    let graph = session.graph();
    let step = SPAWN_BUFFER + 1.0;
    let reach = (graph.galaxy_radius / step).floor() as i32;
    let mut spots = Vec::new();
    for row in -reach..=reach {
        for col in -reach..=reach {
            let (x, y) = (f64::from(col) * step, f64::from(row) * step);
            let clear = x.hypot(y) <= graph.galaxy_radius
                && graph
                    .systems
                    .values()
                    .all(|s| (s.x - x).hypot(s.y - y) > step);
            if clear {
                spots.push((x, y));
                if spots.len() == n {
                    return spots;
                }
            }
        }
    }
    panic!("only {} free spots", spots.len());
}

fn findings(session: &Session) -> BTreeSet<(String, Vec<u32>, String)> {
    session
        .validate()
        .into_iter()
        .map(|issue| {
            (
                issue.code.to_string(),
                issue.systems,
                issue.message.to_string(),
            )
        })
        .collect()
}
