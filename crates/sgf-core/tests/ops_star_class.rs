//! The star class op on both sample saves: the diff each change produces is snapshotted,
//! the projection and a reload of the edited bytes read the new class, the details read
//! the new body classes, and undo puts the original bytes back.

use sgf_core::entity::get_planet_page;
use sgf_core::ops::{Op, OpError, StarBody};
use sgf_core::projections::galaxy::SystemNode;
use sgf_core::session::{OpResult, Session};

use crate::common;
use common::edit::planet_text;
use common::examples;
use common::{current, open, open_4_5, open_4_6, reprojected};

fn set(id: u32, class: &str, bodies: &[(u32, &str)]) -> Op {
    Op::SetStarClass {
        system: id,
        class: class.to_owned(),
        bodies: bodies
            .iter()
            .map(|&(planet, class)| StarBody {
                body: planet,
                class: class.to_owned(),
            })
            .collect(),
    }
}

fn star_class(session: &Session, id: u32) -> String {
    session.graph().systems[&id].star_class.clone()
}

fn body_class(session: &Session, id: u32, planet: u32) -> String {
    let planets = common::planets(session, id);
    let body = planets.into_iter().find(|p| p.id == planet);
    body.expect("the body").class
}

/// Round-trip and snapshot `op` on system `id`, and check the projection, the map delta and
/// the details read the new class and body classes.
fn change(session: &mut Session, op: Op, snapshot: &str) -> OpResult {
    let Op::SetStarClass {
        system: id,
        class,
        bodies,
    } = op.clone()
    else {
        unreachable!("a star class op")
    };
    let step = common::field_step(session, snapshot, op, |s| star_class(s, id));
    assert_eq!(step.after, class, "{snapshot}");
    let result = step.result;
    let edit = session.edit_result(result.clone());
    let delta = edit
        .delta
        .systems
        .iter()
        .find(|s| s.id == id)
        .expect("the system reaches the map");
    assert_eq!(delta.star_class, class, "{snapshot}: reaches the app");
    for body in &bodies {
        assert_eq!(
            body_class(session, id, body.body),
            body.class,
            "{snapshot}: details"
        );
    }
    result
}

#[test]
fn the_4_5_samples_g_star_becomes_a_pulsar_and_back() {
    let mut session = open_4_5();
    assert_eq!(star_class(&session, 1), "sc_g");
    let result = change(
        &mut session,
        set(1, "sc_pulsar", &[(584, "pc_pulsar")]),
        "g_to_pulsar_4_5",
    );
    assert_eq!(
        result.entry.description.to_string(),
        format!(
            "Set the star class of {} #1 from sc_g to sc_pulsar",
            session.graph().systems[&1].display_name()
        )
    );
}

#[test]
fn the_4_4_samples_g_star_becomes_a_pulsar() {
    let mut session = open();
    assert_eq!(star_class(&session, 1), "sc_g");
    change(
        &mut session,
        set(1, "sc_pulsar", &[(748, "pc_pulsar")]),
        "g_to_pulsar_4_4",
    );
}

#[test]
fn a_binary_system_rewrites_both_of_its_stars() {
    let op = set(
        35,
        "sc_binary_7",
        &[(1063, "pc_k_star"), (1064, "pc_f_star")],
    );
    let mut session = open();
    assert_eq!(star_class(&session, 35), "sc_binary_2");
    change(&mut session, op, "binary_2_to_binary_7");
}

/// As a planet's own does with its class, a star's landscape goes with the old star type.
#[test]
fn a_stars_own_landscape_goes_with_its_old_type() {
    let landscape = |session: &Session| {
        let page = get_planet_page(session.doc(), 584).expect("the star's page");
        page.landscape
    };
    let mut session = open_4_5();
    session
        .apply(Op::SetBodyLandscape {
            body: 584,
            landscape: Some("pc_gaia".to_owned()),
        })
        .expect("a landscape");
    let step = common::field_step(
        &mut session,
        "landscape_goes_4_5",
        set(1, "sc_pulsar", &[(584, "pc_pulsar")]),
        landscape,
    );
    assert_eq!(step.before.as_deref(), Some("pc_gaia"));
    assert_eq!(step.after, None);
    session
        .apply(set(1, "sc_g", &[(584, "pc_g_star")]))
        .expect("the old class again");
    assert_eq!(landscape(&session), None, "the landscape stays gone");
}

/// The Infernals' events give the 4.6 sample's red giant 553648128 a model of its own, which the
/// game's `change_pc` takes off with the old class.
#[test]
fn a_stars_own_model_goes_with_its_old_type() {
    let model = |session: &Session| {
        let page = get_planet_page(session.doc(), 553_648_128).expect("the star's page");
        page.entity_name
    };
    let mut session = open_4_6();
    let step = common::field_step(
        &mut session,
        "model_goes_4_6",
        set(459, "sc_g", &[(553_648_128, "pc_g_star")]),
        model,
    );
    assert_eq!(
        step.before.as_deref(),
        Some("red_giant_tunnel_faint_class_star_entity")
    );
    assert_eq!(step.after, None);
}

#[test]
fn a_star_that_keeps_its_type_keeps_its_landscape() {
    let mut session = open();
    for star in [1063, 1064] {
        session
            .apply(Op::SetBodyLandscape {
                body: star,
                landscape: Some("pc_gaia".to_owned()),
            })
            .expect("a landscape");
    }
    let given = current(&session);
    let kept = body_class(&session, 35, 1064);
    session
        .apply(set(
            35,
            "sc_binary_7",
            &[(1063, "pc_k_star"), (1064, &kept)],
        ))
        .expect("one star's type");
    assert!(!planet_text(&session, 1063).contains("picture="));
    assert!(planet_text(&session, 1064).contains("picture=\"pc_gaia\""));
    session.undo().expect("undo").expect("an edit");
    assert_eq!(current(&session), given);
}

#[test]
fn a_star_class_is_refused_where_it_names_no_body_of_the_system_or_changes_nothing() {
    let mut session = open();
    let refusals = [
        (
            set(99_999, "sc_pulsar", &[(748, "pc_pulsar")]),
            "System #99999 doesn't exist.",
        ),
        (
            set(1, "", &[(748, "pc_pulsar")]),
            "Nothing was entered for a star class.",
        ),
        (
            set(1, "sc_\"pulsar", &[(748, "pc_pulsar")]),
            "Can't use \"sc_\\\"pulsar\" as a star class. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
        ),
        (set(1, "sc_pulsar", &[]), "No star was given to change."),
        (
            set(1, "sc_pulsar", &[(1063, "pc_pulsar")]),
            "Planet #1063 isn't in system #1.",
        ),
        (
            set(1, "sc_binary_1", &[(748, "pc_a_star"), (748, "pc_pulsar")]),
            "Planet #748 is listed more than once.",
        ),
        (
            set(1, "sc_pulsar", &[(748, "")]),
            "On star Grugmora #748: Nothing was entered for a planet class.",
        ),
        (
            set(1, "sc_g", &[(748, "pc_g_star")]),
            "The star type of Grugmora #1 is already sc_g, with those star bodies.",
        ),
    ];
    common::assert_refusals(&mut session, refusals);
}

#[test]
fn a_body_alone_changes_when_the_star_class_already_stands() {
    let mut session = open();
    let result = session
        .apply(set(1, "sc_g", &[(748, "pc_pulsar")]))
        .expect("rewrite the body alone");
    assert_eq!(result.details_stale, [1]);
    assert_eq!(star_class(&session, 1), "sc_g");
    assert_eq!(body_class(&session, 1, 748), "pc_pulsar");
    session.undo().expect("undo").expect("something to undo");
    assert_eq!(current(&session), session.doc().original());
}

#[test]
fn a_star_class_change_rereads_its_bodies_and_keeps_the_other_systems_details() {
    let mut session = open();
    session.warm_details().expect("build details");
    let other = session
        .details()
        .unwrap()
        .raw(35)
        .cloned()
        .expect("system 35's details");
    let kept = |session: &Session, step: &str| {
        let details = session
            .built_details()
            .unwrap_or_else(|| panic!("{step} dropped the details"));
        assert_eq!(details.raw(35), Some(&other), "{step}");
    };

    session
        .apply(set(1, "sc_pulsar", &[(748, "pc_pulsar")]))
        .expect("set the star class");
    kept(&session, "the apply");
    assert_eq!(body_class(&session, 1, 748), "pc_pulsar");

    let undone = session.undo().expect("undo").expect("something to undo");
    assert_eq!(undone.details_stale, [1], "the undo re-reads the system");
    kept(&session, "the undo");
    assert_eq!(body_class(&session, 1, 748), "pc_g_star");

    session.redo().expect("redo").expect("something to redo");
    kept(&session, "the redo");
    assert_eq!(body_class(&session, 1, 748), "pc_pulsar");
}

#[test]
fn a_batch_of_star_classes_is_one_step_that_undoes_to_the_original_bytes() {
    let mut session = open();
    let batch = Op::Batch {
        description: sgf_core::message::Message::new("ops.set").arg("what", "two star classes"),
        ops: vec![
            set(1, "sc_pulsar", &[(748, "pc_pulsar")]),
            set(
                35,
                "sc_binary_7",
                &[(1063, "pc_k_star"), (1064, "pc_f_star")],
            ),
        ],
    };
    let result = session.apply(batch).expect("apply the batch");
    assert_eq!(result.details_stale, [1, 35]);
    assert_eq!(star_class(&session, 1), "sc_pulsar");
    assert_eq!(star_class(&session, 35), "sc_binary_7");
    assert_eq!(body_class(&session, 1, 748), "pc_pulsar");
    assert_eq!(body_class(&session, 35, 1063), "pc_k_star");
    assert_eq!(body_class(&session, 35, 1064), "pc_f_star");
    assert_eq!(session.history().undo.len(), 1);

    session.undo().expect("undo").expect("something to undo");
    assert_eq!(current(&session), session.doc().original());
    assert_eq!(star_class(&session, 1), "sc_g");
    assert_eq!(star_class(&session, 35), "sc_binary_2");
    assert_eq!(body_class(&session, 1, 748), "pc_g_star");
}

#[test]
fn a_refused_member_leaves_the_whole_batch_unapplied() {
    let mut session = open();
    let batch = Op::Batch {
        description: sgf_core::message::Message::new("ops.set").arg("what", "two star classes"),
        ops: vec![
            set(1, "sc_pulsar", &[(748, "pc_pulsar")]),
            set(35, "sc_binary_7", &[(748, "pc_k_star")]),
        ],
    };
    let error = session.apply(batch).expect_err("748 is not a body of 35");
    assert!(
        matches!(
            error,
            OpError::NotABody {
                body: 748,
                system: 35
            }
        ),
        "{error}"
    );
    assert!(!session.doc().is_dirty());
    assert!(session.history().undo.is_empty());
    assert_eq!(current(&session), session.doc().original());
    assert_eq!(star_class(&session, 1), "sc_g");
    assert_eq!(body_class(&session, 1, 748), "pc_g_star");
}

fn bodies(system: &SystemNode) -> Vec<(String, Option<u32>)> {
    system
        .bodies
        .as_ref()
        .expect("a save system lists its bodies")
        .iter()
        .map(|b| (b.class.clone(), b.size))
        .collect()
}

#[test]
fn a_binarys_bodies_are_read_at_load_and_follow_a_change_of_one_star() {
    let mut session = open_4_5();
    let system = &session.graph().systems[&5];
    assert_eq!(system.star_class, "sc_binary_7");
    let loaded = bodies(system);
    assert_eq!(loaded.len(), 9);
    assert_eq!(
        loaded[..3],
        [
            ("pc_k_star".to_owned(), Some(33)),
            ("pc_f_star".to_owned(), Some(20)),
            ("pc_gas_giant".to_owned(), Some(22)),
        ]
    );

    let result = session
        .apply(set(5, "sc_binary_7", &[(619, "pc_t_star")]))
        .expect("rewrite the second star alone");
    let edit = session.edit_result(result);
    let sent = edit
        .delta
        .systems
        .iter()
        .find(|s| s.id == 5)
        .expect("the system reaches the map");
    let mut expected = loaded.clone();
    expected[1] = ("pc_t_star".to_owned(), Some(20));
    assert_eq!(bodies(sent), expected, "the delta");
    assert_eq!(
        bodies(&session.graph().systems[&5]),
        expected,
        "the projection"
    );
    assert_eq!(
        bodies(&reprojected(&session).systems[&5]),
        expected,
        "a reload"
    );

    let undone = session.undo().expect("undo").expect("something to undo");
    let edit = session.edit_result(undone);
    let sent = edit
        .delta
        .systems
        .iter()
        .find(|s| s.id == 5)
        .expect("undo reaches the map");
    assert_eq!(bodies(sent), loaded, "undo");
}

#[test]
fn a_scenario_system_carries_no_bodies() {
    let scenario = examples::scenario();
    assert!(
        scenario
            .graph()
            .systems
            .values()
            .all(|s| s.bodies.is_none())
    );
}
