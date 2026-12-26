//! The ambient objects a moved body takes along: those that stand at it, such as the debris round
//! a ruined orbital ring, and those attached to it.

use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common;
use crate::ops_move_planet::{body, move_planet};
use common::diff::consistent_step;
use common::edit::system_text;
use common::{current, open_4_5, text};

/// Object `id`'s two points, its own and the one it is drawn from, each with its system.
fn stands(session: &Session, id: u32) -> [(f64, f64, u32); 2] {
    let text = text(session);
    let start = text.find("\nambient_object=\n").expect("the table");
    let start = start
        + text[start..]
            .find(&format!("\n\t{id}=\n"))
            .expect("the row");
    let row = &text[start..start + text[start..].find("\n\t}\n").expect("its end")];
    let values = |key: &str| -> Vec<&str> {
        let found = row.lines().filter_map(|line| line.trim().strip_prefix(key));
        found.collect()
    };
    let (x, y, origin) = (values("x="), values("y="), values("origin="));
    [0, 1].map(|i| {
        let point = [x[i], y[i]].map(|v| v.parse::<f64>().expect("a coordinate"));
        (point[0], point[1], origin[i].parse().expect("a system"))
    })
}

fn listed(session: &Session, system: u32) -> Vec<u32> {
    let text = system_text(session, system);
    let Some((_, list)) = text.split_once("\n\t\tambient_object=\n\t\t{\n") else {
        return Vec::new();
    };
    let ids = list.split_once('}').expect("its end").0;
    ids.split_whitespace()
        .map(|id| id.parse().expect("an id"))
        .collect()
}

/// Whether `now` is `was` moved by the step from `from` to `to`, in system `system`.
fn stepped(
    was: [(f64, f64, u32); 2],
    now: [(f64, f64, u32); 2],
    [from, to]: [(f64, f64); 2],
    system: u32,
) -> bool {
    was.iter().zip(now).all(|(was, now)| {
        (now.0 - was.0 - (to.0 - from.0)).abs() < 0.001
            && (now.1 - was.1 - (to.1 - from.1)).abs() < 0.001
            && now.2 == system
    })
}

/// The debris `objects` round the ruined ring at planet `planet` of system `from` goes to `to`
/// with it and comes back, in the session as `open` gives it.
fn goes_along(open: impl Fn() -> Session, planet: u32, objects: &[u32], [from, to]: [u32; 2]) {
    let mut session = open();
    let before = current(&session);
    let left: Vec<u32> = listed(&session, from)
        .into_iter()
        .filter(|id| !objects.contains(id))
        .collect();
    let held = listed(&session, to);
    let was: Vec<_> = objects.iter().map(|&id| stands(&session, id)).collect();
    let point = |session: &Session, system| body(session, system, planet).at.expect("a point");
    let start = point(&session, from);

    consistent_step(&mut session, "the move", move_planet(planet, to));
    let end = point(&session, to);
    for (&id, &was) in objects.iter().zip(&was) {
        let now = stands(&session, id);
        assert!(stepped(was, now, [start, end], to), "{id}: {was:?} {now:?}");
    }
    assert_eq!(listed(&session, from), left);
    assert_eq!(listed(&session, to), [&held[..], objects].concat());

    session.undo().expect("undo").expect("an op");
    assert_eq!(current(&session), before);
}

/// Ring 10 of the 4.6 save, and its debris with it, stands a little off planet 677.
#[test]
fn a_ruined_rings_debris_goes_with_its_planet() {
    let late = |path: &'static str| move || Session::open(path).expect("open the late sample");
    goes_along(late(common::SAMPLE_4_6_LATE), 677, &[702, 703], [19, 188]);
    goes_along(late(common::SAMPLE_4_5_LATE), 1897, &[854, 855], [136, 87]);
    goes_along(open_4_5, 936, &[101, 102], [38, 216]);
}

/// Object 5 stands at planet 377 of system 389 as well as attached to it, and object 116 is
/// attached to 1019 of system 46 from a point of its own.
#[test]
fn an_attached_object_goes_with_its_planet() {
    for (planet, from, to) in [(377, 389, 216), (1019, 46, 216)] {
        let session = open_4_5();
        let text = text(&session);
        let attached: Vec<u32> = listed(&session, from)
            .into_iter()
            .filter(|id| {
                let start = text.find("\nambient_object=\n").expect("the table");
                let row = text[start..]
                    .split_once(&format!("\n\t{id}=\n"))
                    .expect("the row")
                    .1;
                let row = row.split_once("\n\t}\n").expect("its end").0;
                row.contains(&format!("type=2\n\t\t\t\tid={planet}\n"))
            })
            .collect();
        assert!(!attached.is_empty(), "{planet}");
        goes_along(open_4_5, planet, &attached, [from, to]);
    }
}

/// Within its system a planet takes its debris along too.
#[test]
fn a_move_within_the_system_takes_the_debris() {
    let mut session = open_4_5();
    let was = [101, 102].map(|id| stands(&session, id));
    let point = |session: &Session| body(session, 38, 936).at.expect("a point");
    let start = point(&session);
    let ids = listed(&session, 38);
    consistent_step(
        &mut session,
        "the move",
        Op::MoveBody {
            system: 38,
            body: 936,
            radius: 100.0,
            angle: 10.0,
        },
    );
    let end = point(&session);
    for (id, was) in [101, 102].into_iter().zip(was) {
        let now = stands(&session, id);
        assert!(stepped(was, now, [start, end], 38), "{id}: {was:?} {now:?}");
    }
    assert_eq!(listed(&session, 38), ids);
}
