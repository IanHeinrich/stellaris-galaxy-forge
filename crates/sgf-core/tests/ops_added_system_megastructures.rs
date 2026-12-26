//! What a removal and a reroll of an added system do with the megastructures added in it: they
//! go with it, their bypasses and what their construction wrote included, and follow it to a
//! lower id. A planet one of them names is not deleted from under it.

use sgf_core::entity::EntityKind;
use sgf_core::ops::{
    ConstructionDeposit, ConstructionModifier, HabitatOrbital, MegastructureConstruction,
    ModifierHost, NewBypass, NewMegastructure, NewMegastructurePlace, Op, OpError, TimedModifier,
    VariableStep,
};
use sgf_core::session::Session;

use crate::common;
use common::diff::consistent_step;
use common::examples::{chors_ring, sol_habitat, sol_nexus, sol_shipyard};
use common::line_diff::line_diff;
use common::spec::{SAMPLE_4_5, rerolled, small};
use common::{entity_text, free_spots, open_4_5, open_4_6, planet_ids, text};

/// A sample save, with the ids of the first system and the first megastructure added to it.
type Save = (&'static str, fn() -> Session, u32, u32);
const SAVES: [Save; 2] = [("4_5", open_4_5, 601, 16), ("4_6", open_4_6, 600, 15)];

fn apply(session: &mut Session, ops: impl IntoIterator<Item = Op>) {
    for op in ops {
        let sent = format!("{op:?}");
        (session.apply(op)).unwrap_or_else(|e| panic!("{sent}: {e}"));
    }
}

#[track_caller]
fn assert_same(session: &Session, expected: &Session, what: &str) {
    let (held, wanted) = (text(session), text(expected));
    let diff = || line_diff(&wanted, &held, ("wanted", "held"));
    assert!(held == wanted, "{what}: {}", diff());
}

/// A star with one planet, at the `n`th free spot of the save.
fn add_system(session: &mut Session, n: usize) {
    let at = free_spots(session, 1, 40.0)[0];
    let spec = small(&format!("Added_{n}"), at, Vec::new());
    apply(session, [Op::AddSystemFromSpec { spec }]);
}

fn row(system: u32, spec: NewMegastructure) -> Op {
    Op::AddMegastructure { system, spec }
}

fn bypass(system: u32, kind: &str, bypass: &str) -> Op {
    let spec = NewMegastructure {
        kind: kind.to_owned(),
        at: NewMegastructurePlace::Free { x: 30.0, y: -20.0 },
        owner: Some(0),
        bypass: Some(NewBypass {
            kind: bypass.to_owned(),
            active: true,
        }),
        ..NewMegastructure::default()
    };
    row(system, spec)
}

fn gateway(system: u32) -> Op {
    bypass(system, "gateway_final", "gateway")
}

/// A habitat round `body` with the orbital that comes with the first.
fn habitat(body: u32) -> Op {
    let Op::AddHabitat { mut habitat, .. } = sol_habitat() else {
        unreachable!("a habitat");
    };
    habitat.orbital = Some(HabitatOrbital {
        kind: "habitat_major_orbital".to_owned(),
        owner: Some(0),
        culture: None,
        name: None,
        system_name: None,
    });
    Op::AddHabitat { body, habitat }
}

/// `op`'s megastructure on `body` of `system`.
fn moved_to(op: Op, system: u32, body: u32) -> Op {
    let Op::AddMegastructure { mut spec, .. } = op else {
        unreachable!("a megastructure");
    };
    let NewMegastructurePlace::Body { body: on, .. } = &mut spec.at else {
        unreachable!("on a body");
    };
    *on = body;
    row(system, spec)
}

/// A structure on `body` whose construction marks the body and the system, gives the body a
/// deposit and raises a variable of its owner.
fn constructed(system: u32, body: u32) -> Op {
    let modifier = |on| ConstructionModifier {
        on,
        timed: TimedModifier {
            modifier: "orbital_arc_furnace_4_mod".to_owned(),
            days: None,
        },
    };
    let op = moved_to(sol_nexus(), system, body);
    let Op::AddMegastructure { mut spec, .. } = op else {
        unreachable!("a megastructure");
    };
    spec.construction = Some(MegastructureConstruction {
        modifiers: vec![
            modifier(ModifierHost::System),
            modifier(ModifierHost::Body { body }),
        ],
        deposits: vec![ConstructionDeposit {
            body,
            kind: "d_arc_furnace_4".to_owned(),
        }],
        variables: vec![VariableStep {
            variable: "arc_furnace_counter".to_owned(),
            by: 1,
        }],
    });
    row(system, spec)
}

/// `op`'s structure for a system that has its modifier already.
fn without_system_modifier(mut op: Op) -> Op {
    if let Op::AddMegastructure { spec, .. } = &mut op
        && let Some(built) = &mut spec.construction
    {
        built
            .modifiers
            .retain(|item| item.on != ModifierHost::System);
    }
    op
}

fn ring(system: u32) -> Op {
    let Op::AddRingWorld { owner, ring, .. } = chors_ring(Some(0)) else {
        unreachable!("a ring world");
    };
    Op::AddRingWorld {
        system,
        owner,
        ring,
    }
}

/// Edits that each write megastructures in `system`, whose star and planet are `bodies`.
fn building(system: u32, bodies: &[u32]) -> Vec<(&'static str, Vec<Op>)> {
    let (star, planet) = (bodies[0], bodies[1]);
    vec![
        ("a habitat's orbital", vec![habitat(planet)]),
        ("two habitats", vec![habitat(planet), habitat(planet)]),
        ("a structure", vec![constructed(system, planet)]),
        ("a shipyard", vec![moved_to(sol_shipyard(), system, planet)]),
        ("a gateway", vec![gateway(system)]),
        (
            "a relay",
            vec![bypass(system, "hyper_relay", "relay_bypass")],
        ),
        ("an L-Gate", vec![bypass(system, "lgate_base", "lgate")]),
        ("a ring world", vec![ring(system)]),
        (
            "all of them",
            vec![
                constructed(system, star),
                without_system_modifier(constructed(system, planet)),
                habitat(planet),
                gateway(system),
                bypass(system, "lgate_base", "lgate"),
            ],
        ),
    ]
}

#[test]
fn a_removed_system_takes_its_megastructures() {
    for (label, open, system, _) in SAVES {
        let opened = open();
        let mut added = opened.clone();
        add_system(&mut added, 0);
        let bodies = planet_ids(&added, system);
        for (what, edits) in building(system, &bodies) {
            let mut session = added.clone();
            apply(&mut session, edits);
            let what = format!("{what} on {label}");
            consistent_step(&mut session, &what, Op::RemoveSystem { system });
            assert_same(&session, &opened, &what);
            session.undo().expect("undo").expect("the removal");
            apply(&mut session, [Op::DeleteSystem { system }]);
            assert_same(&session, &opened, &what);
        }
    }
}

#[test]
fn another_gateway_loses_its_links_to_a_removed_systems() {
    for (label, open, first, _) in SAVES {
        let second = first + 1;
        let mut linked = open();
        apply(&mut linked, [gateway(169)]);
        let mut session = linked.clone();
        for n in 0..2 {
            add_system(&mut session, n);
        }
        apply(&mut session, [gateway(first), gateway(second)]);
        let both = Op::RemoveSystems {
            systems: vec![first, second],
        };
        consistent_step(&mut session, label, both);
        assert_same(&session, &linked, label);

        session.undo().expect("undo").expect("the removal");
        for _ in 0..2 {
            consistent_step(&mut session, label, Op::RemoveSystem { system: first });
        }
        assert_same(&session, &linked, label);
    }
}

#[test]
fn megastructures_follow_their_system_to_a_lower_id() {
    for (label, open, first, _) in SAVES {
        let second = first + 1;
        let mut added = open();
        for n in 0..2 {
            add_system(&mut added, n);
        }
        let bodies = planet_ids(&added, second);
        for (what, edits) in building(second, &bodies) {
            let what = format!("{what} on {label}");
            let mut session = added.clone();
            apply(&mut session, edits);
            for _ in 0..2 {
                consistent_step(&mut session, &what, Op::RemoveSystem { system: first });
            }
            assert_same(&session, &open(), &what);
        }
    }
}

#[test]
fn a_structure_is_removed_alone_after_its_system_took_a_lower_id() {
    for (label, open, first, megastructure) in SAVES {
        let mut expected = open();
        for n in 0..2 {
            add_system(&mut expected, n);
        }
        let planet = planet_ids(&expected, first + 1)[1];
        let mut session = expected.clone();
        apply(&mut session, [constructed(first + 1, planet)]);
        for session in [&mut session, &mut expected] {
            apply(session, [Op::RemoveSystem { system: first }]);
        }
        let row = entity_text(&session, EntityKind::Megastructure, megastructure);
        assert!(row.contains(&format!("origin={first}\n")), "{label}: {row}");
        consistent_step(
            &mut session,
            label,
            Op::RemoveMegastructure { megastructure },
        );
        assert_same(&session, &expected, label);
    }
}

#[test]
fn a_reroll_takes_the_systems_megastructures() {
    for (label, open, system, _) in SAVES {
        let mut added = open();
        add_system(&mut added, 0);
        let bodies = planet_ids(&added, system);
        let spec = rerolled(small("Again", (0.0, 0.0), Vec::new()));
        let reroll = Op::ReplaceSystemFromSpec { system, spec };
        let mut expected = added.clone();
        apply(&mut expected, [reroll.clone()]);
        for (what, edits) in building(system, &bodies) {
            let what = format!("{what} on {label}");
            let mut session = added.clone();
            apply(&mut session, edits);
            consistent_step(&mut session, &what, reroll.clone());
            assert_same(&session, &expected, &what);
        }
    }
}

#[test]
fn an_added_planet_a_megastructure_names_is_not_deleted() {
    let system = SAMPLE_4_5.id;
    let mut added = open_4_5();
    add_system(&mut added, 0);
    let planet = planet_ids(&added, system)[1];
    let mut session = added.clone();
    apply(&mut session, [constructed(system, planet)]);
    let before = text(&session);
    let delete = Op::DeleteBody { body: planet };
    let error = session.apply(delete.clone()).expect_err("refused");
    let OpError::PlanetKept { body, reason, .. } = &error else {
        panic!("{error}");
    };
    assert_eq!(*body, planet);
    assert_eq!(reason.key, "errors.reason.holds_megastructure");
    assert!(text(&session) == before);

    apply(
        &mut session,
        [Op::RemoveMegastructure { megastructure: 16 }],
    );
    assert_same(&session, &added, "the structure removed");
    consistent_step(&mut session, "the planet", delete);
}

#[test]
fn an_added_planets_habitat_is_deleted_with_its_orbital() {
    let system = SAMPLE_4_5.id;
    let mut session = open_4_5();
    add_system(&mut session, 0);
    let planet = planet_ids(&session, system)[1];
    let without = text(&session);
    apply(&mut session, [habitat(planet)]);
    let habitat = *planet_ids(&session, system).last().expect("the habitat");
    consistent_step(
        &mut session,
        "the habitat",
        Op::DeleteBody { body: habitat },
    );
    let orbitals = |save: &str| save.matches("\"habitat_major_orbital\"").count();
    assert_eq!(orbitals(&text(&session)), orbitals(&without));
    consistent_step(&mut session, "its planet", Op::DeleteBody { body: planet });
}
