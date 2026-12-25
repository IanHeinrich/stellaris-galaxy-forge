//! What the nebula ops leave on the member systems of the real 4.5 sample: the modifiers
//! and the cloud each system gains when it enters its first nebula and loses when it
//! leaves its last, and the turbulence a nebula's members are switched to. Each op's diff
//! is snapshotted, and undo and redo put back the bytes. A 3.4 save gets none.

use sgf_core::ops::{Op, OpError, SystemMove};
use sgf_core::projections::galaxy::Turbulence;

use crate::common;
use common::diff::{report, round_trip_step};
use common::spec::{body, mura, rerolled, star};
use common::{SAMPLE_4_5, current, open_3_4, open_4_5};

const DEMONS_EYE: usize = 0;
const NYTHRAN_EXPANSE: usize = 5;
const BOK_GLOBULE_BADLANDS: usize = 6;
/// The id Mura takes when it is added to the 4.5 sample.
const MURA: u32 = 601;
/// A clear patch one jump from the player's capital: radius 30 reaches four systems in no
/// nebula.
const NEAR_THE_CAPITAL: (f64, f64, f64) = (-362.33, -136.56, 30.0);
/// Inside Nythran Expanse's radius and clear of its systems.
const IN_NYTHRAN_EXPANSE: (f64, f64) = (-330.0, -75.0);

#[test]
fn nebula_ops_dress_the_systems_they_take_in_and_undress_the_ones_they_let_go() {
    let (x, y, radius) = NEAR_THE_CAPITAL;
    let cases = [
        (
            "footprint_add",
            Op::AddNebula {
                x,
                y,
                radius,
                name: None,
            },
        ),
        (
            "footprint_remove_game_nebula",
            Op::RemoveNebula { index: DEMONS_EYE },
        ),
        (
            "footprint_radius_grow",
            Op::SetNebulaRadius {
                index: NYTHRAN_EXPANSE,
                radius: 45.0,
            },
        ),
        (
            "footprint_radius_shrink",
            Op::SetNebulaRadius {
                index: DEMONS_EYE,
                radius: 15.0,
            },
        ),
        (
            "footprint_move_nebula",
            Op::MoveNebula {
                index: NYTHRAN_EXPANSE,
                x: -328.98,
                y: -56.62,
            },
        ),
        (
            "footprint_move_systems",
            Op::MoveSystems {
                moves: vec![
                    SystemMove {
                        system: 171,
                        x: -250.0,
                        y: -20.0,
                    },
                    SystemMove {
                        system: 64,
                        x: -340.0,
                        y: -60.0,
                    },
                ],
            },
        ),
    ];
    for (name, op) in cases {
        let mut session = open_4_5();
        let original = session.doc().original().to_vec();
        let result = round_trip_step(&mut session, name, op);
        common::snapshot(name, &report(&session, &result));

        let back = match name {
            "footprint_add" => Op::RemoveNebula { index: 9 },
            "footprint_radius_grow" => Op::SetNebulaRadius {
                index: NYTHRAN_EXPANSE,
                radius: 30.0,
            },
            // The others let systems go, which take new clouds when they join a nebula again.
            _ => continue,
        };
        session.apply(back).expect("take it back");
        assert!(current(&session) == original, "{name}: taken back");
    }
}

#[test]
fn a_nebula_is_made_turbulent_and_calm_again_member_by_member() {
    let mut session = open_4_5();
    assert_eq!(
        session.graph().nebulae[DEMONS_EYE].turbulence,
        Some(Turbulence::Some)
    );
    assert!(session.graph().systems[&0].turbulent);

    let result = round_trip_step(
        &mut session,
        "turbulent",
        Op::SetNebulaTurbulent {
            nebula: DEMONS_EYE,
            turbulent: true,
        },
    );
    common::snapshot("footprint_turbulent", &report(&session, &result));
    assert_eq!(
        session.graph().nebulae[DEMONS_EYE].turbulence,
        Some(Turbulence::All)
    );
    assert!(
        session.edit_result(result.clone()).delta.nebulae.is_some(),
        "the map is sent the nebulae again"
    );
    session
        .apply(Op::SetNebulaTurbulent {
            nebula: DEMONS_EYE,
            turbulent: false,
        })
        .expect("calm it again");
    assert_eq!(
        session.graph().nebulae[DEMONS_EYE].turbulence,
        Some(Turbulence::None)
    );

    let mut session = open_4_5();
    let result = round_trip_step(
        &mut session,
        "calm",
        Op::SetNebulaTurbulent {
            nebula: DEMONS_EYE,
            turbulent: false,
        },
    );
    common::snapshot("footprint_calm", &report(&session, &result));
    assert_eq!(
        session.graph().nebulae[DEMONS_EYE].turbulence,
        Some(Turbulence::None)
    );
    assert!(!session.graph().systems[&0].turbulent);
    assert!(matches!(
        session.apply(Op::SetNebulaTurbulent {
            nebula: DEMONS_EYE,
            turbulent: false,
        }),
        Err(OpError::Unchanged { .. })
    ));

    let mut session = open_4_5();
    let result = session
        .apply(Op::SetNebulaTurbulent {
            nebula: BOK_GLOBULE_BADLANDS,
            turbulent: true,
        })
        .expect("a home system is made turbulent too");
    assert!(
        result.entry.description.to_string().contains("home system"),
        "{}",
        result.entry.description
    );
}

#[test]
fn a_save_without_first_contact_gets_clouds_and_no_cloaking() {
    let mut session = common::open_edited_sample(SAMPLE_4_5, |_, meta| {
        *meta = meta.replace("\t\"First Contact Story Pack\"\n", "");
    });
    let (x, y, radius) = NEAR_THE_CAPITAL;
    session
        .apply(Op::AddNebula {
            x,
            y,
            radius,
            name: None,
        })
        .expect("add a nebula");
    let added = common::diff::unified_diff(&session, None);
    assert_eq!(added.matches("\tdata=\"nebula_").count(), 4, "{added}");
    assert!(!added.contains("nebula_cloaking"), "{added}");
}

/// A system added in the session, taken into a nebula and rolled again keeps its cloud,
/// moved beside the new star and retyped for its class, and gives it back when removed.
#[test]
fn a_rerolled_member_keeps_its_cloud_until_it_is_removed() {
    let mut session = open_4_5();
    let original = session.doc().original().to_vec();
    session
        .apply(Op::AddSystemFromSpec { spec: mura() })
        .expect("add Mura");
    round_trip_step(
        &mut session,
        "move Mura into Nythran Expanse",
        Op::MoveSystem {
            system: MURA,
            x: -330.0,
            y: -75.0,
        },
    );
    let mut spec = rerolled(mura());
    spec.star_class = "sc_b".to_owned();
    spec.star = star(body("pc_b_star", 30, 0.0, 0.0, 0));
    let rolled = round_trip_step(
        &mut session,
        "reroll Mura",
        Op::ReplaceSystemFromSpec { system: MURA, spec },
    );
    common::snapshot("footprint_reroll", &report(&session, &rolled));
    round_trip_step(
        &mut session,
        "remove Mura",
        Op::RemoveSystem { system: MURA },
    );
    assert!(
        current(&session) == original,
        "removing Mura left something behind"
    );
}

/// A system added inside a nebula's radius joins it as a move into it would: its member
/// line, its cloud and the cloaking modifier, which its removal takes out again.
#[test]
fn a_system_added_inside_a_nebula_joins_it() {
    let mut session = common::open_4_5();
    let original = session.doc().original().to_vec();
    let mut spec = mura();
    (spec.x, spec.y) = IN_NYTHRAN_EXPANSE;
    let added = round_trip_step(
        &mut session,
        "add Mura inside",
        Op::AddSystemFromSpec { spec },
    );
    assert_eq!(session.graph().systems[&MURA].nebula, Some(NYTHRAN_EXPANSE));
    let diff = common::diff::unified_diff(&session, None);
    assert!(
        diff.contains(&format!("+\tgalactic_object={MURA}\n")),
        "{diff}"
    );
    assert!(diff.contains("+\t\tdata=\"nebula_"), "{diff}");
    assert!(diff.contains("modifier=\"nebula_cloaking\""), "{diff}");
    common::snapshot("footprint_add_system_inside", &report(&session, &added));

    session
        .apply(Op::RemoveSystem { system: MURA })
        .expect("remove it");
    assert!(
        current(&session) == original,
        "the removal left the membership behind"
    );
}

/// A Stellaris 3.4.5 save keeps to the member lines: its ambient objects are written in
/// another shape, so no cloud or modifier is written.
#[test]
fn a_3_4_save_moves_members_and_writes_no_clouds() {
    let mut session = open_3_4();
    let nebula = session.graph().nebulae[0].clone();
    let outsider = (session.graph().systems.values())
        .filter(|s| s.nebula.is_none())
        .map(|s| s.id)
        .min()
        .expect("a system in no nebula");
    round_trip_step(
        &mut session,
        "shrink",
        Op::SetNebulaRadius {
            index: 0,
            radius: 1.0,
        },
    );
    round_trip_step(
        &mut session,
        "move in",
        Op::MoveSystem {
            system: outsider,
            x: nebula.x,
            y: nebula.y,
        },
    );
    let members = &session.graph().nebulae[0].systems;
    assert!(members.contains(&outsider), "{members:?}");
    assert!(members.len() < nebula.systems.len(), "{members:?}");
    let diff = common::diff::unified_diff(&session, None);
    for written in ["ambient_object", "timed_modifier", "data=", "=none"] {
        assert!(!diff.contains(written), "{written} in {diff}");
    }
}
