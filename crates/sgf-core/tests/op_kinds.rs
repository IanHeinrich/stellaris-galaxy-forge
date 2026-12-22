//! What each document kind takes and what an op reports about its own reach, checked
//! by applying one op of every variant to the sample saves and to a scenario: the ops a
//! kind refuses, the ops a save before Stellaris 4.0 refuses, the systems whose details an
//! op stales, whether it reclassifies, and that details reread in place equal a fresh build.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use sgf_core::format::save::details::{DetailsProjection, RawSystemDetails};
use sgf_core::ops::{DetailsReach, Kinds, Op, OpError};
use sgf_core::placements::Statement;
use sgf_core::projections::galaxy::GalaxyGraph;
use sgf_core::projections::geometry;
use sgf_core::session::Session;
use sgf_core::validate::{Issue, IssueCode};
use sgf_core::views::{Capabilities, DocumentKind, MegastructureAdds};

use crate::common;
use common::examples::{self, one_of_each};
use common::fixture::GRAMMAR;

/// What classifies a system: whether it is there, the initializer it is built from, the
/// name it is labelled by and the wormhole its star flags place.
fn classification(graph: &GalaxyGraph, id: u32) -> Option<(String, String, Option<u32>)> {
    graph.systems.get(&id).map(|system| {
        (
            system.initializer.clone(),
            format!("{:?}", system.name),
            system.wormhole_pair,
        )
    })
}

/// Every system id either graph holds, ascending.
fn every_id(before: &GalaxyGraph, after: &GalaxyGraph) -> Vec<u32> {
    let ids: BTreeSet<u32> = before
        .systems
        .keys()
        .chain(after.systems.keys())
        .copied()
        .collect();
    ids.into_iter().collect()
}

/// The systems `before` and `after` hold differently in what their details come from:
/// whether they are there, their initializer, and their star, whose bodies a save's
/// details list.
fn details_changed(before: &GalaxyGraph, after: &GalaxyGraph) -> Vec<u32> {
    let source = |graph: &GalaxyGraph, id: u32| {
        graph
            .systems
            .get(&id)
            .map(|s| (s.initializer.clone(), s.star_class.clone()))
    };
    every_id(before, after)
        .into_iter()
        .filter(|&id| source(before, id) != source(after, id))
        .collect()
}

/// Each scenario system's ruins, ambient objects and modifiers its `effect` block places, as
/// written, which its details list; empty for a save.
fn placements(session: &Session) -> BTreeMap<u32, Vec<String>> {
    session
        .graph()
        .systems
        .keys()
        .filter_map(|&id| {
            let (src, placed) = session.scenario_system_placements(id)?;
            let written: Vec<String> = placed
                .iter()
                .filter(|p| !matches!(p.statement, Statement::Foreign(_)))
                .map(|p| String::from_utf8_lossy(p.statement.span().slice(src)).into_owned())
                .collect();
            (!written.is_empty()).then_some((id, written))
        })
        .collect()
}

/// Each system's raw details as a save projects them, empty for a scenario, which has
/// none of its own.
fn raw_details(session: &Session) -> BTreeMap<u32, RawSystemDetails> {
    if session.kind() != DocumentKind::Save {
        return BTreeMap::new();
    }
    let details = session.details().expect("details");
    session
        .graph()
        .systems
        .keys()
        .filter_map(|&id| Some((id, details.raw(id)?.clone())))
        .collect()
}

/// Each system's raw details as a build from the session's bytes reads them.
fn fresh_details(session: &Session) -> BTreeMap<u32, RawSystemDetails> {
    let fresh = DetailsProjection::build(
        session.doc(),
        session.graph(),
        Arc::clone(session.star_classes()),
    )
    .expect("a fresh build");
    session
        .graph()
        .systems
        .keys()
        .filter_map(|&id| Some((id, fresh.raw(id)?.clone())))
        .collect()
}

/// The systems whose raw details differ between `before` and `after`.
fn raw_details_changed(
    before: &BTreeMap<u32, RawSystemDetails>,
    after: &BTreeMap<u32, RawSystemDetails>,
) -> BTreeSet<u32> {
    before
        .keys()
        .chain(after.keys())
        .filter(|id| before.get(id) != after.get(id))
        .copied()
        .collect()
}

fn assert_refused(mut session: Session, op: &Op, kind: DocumentKind) {
    let message = format!("not supported for a {kind} document: {}", op.name());
    assert_eq!(
        session.check_op(op).map(|m| m.to_string()),
        Some(message.clone()),
        "{}",
        op.name()
    );
    let error = session.apply_inverse(op.clone()).expect_err("refused");
    assert!(
        matches!(&error, OpError::Unsupported { op: name, kind: k } if *name == op.name() && *k == kind),
        "{}: {error:?}",
        op.name()
    );
    assert_eq!(error.to_string(), message);
    assert!(!session.doc().is_dirty(), "{}", op.name());
}

#[test]
fn each_kind_refuses_exactly_the_ops_its_row_leaves_out() {
    for example in one_of_each() {
        let name = example.name();
        let kinds = example.op().reach().kinds;
        assert!(!kinds.is_empty(), "{name}: some kind takes it");
        if name != "Batch" {
            assert_eq!(Kinds::of_op(name), kinds, "{name}: its name and its row");
        }
        assert_eq!(
            example.save.is_some(),
            kinds.contains(DocumentKind::Save),
            "{name}: a save example where the row names a save"
        );
        assert_eq!(
            example.scenario.is_some(),
            kinds.contains(DocumentKind::Scenario),
            "{name}: a scenario example where the row names a scenario"
        );
        if example.save.is_none() {
            assert_refused(examples::save(), example.op(), DocumentKind::Save);
        }
        if example.scenario.is_none() {
            assert_refused(examples::scenario(), example.op(), DocumentKind::Scenario);
        }
    }
}

/// An op whose row makes it only an inverse is refused when it is sent, with nothing
/// written; undo and `apply_inverse` still take it.
#[test]
fn an_inverse_only_op_is_refused_from_outside() {
    let mut refused = Vec::new();
    for example in one_of_each() {
        let op = example.op().clone();
        if !op.reach().inverse_only {
            continue;
        }
        let message = format!("{} is only an inverse: undo writes it back", op.name());
        let mut session = match example.save {
            Some(_) => (example.open_save)(),
            None => examples::scenario(),
        };
        common::assert_refusals(&mut session, [(op.clone(), message.as_str())]);
        session
            .apply_inverse(op)
            .unwrap_or_else(|e| panic!("{}: {e}", example.name()));
        refused.push(example.name());
    }
    assert!(!refused.is_empty(), "some row is only an inverse");
}

/// The ops that write only what a scenario system's `effect` block places: in a scenario, the
/// systems they stale keep their bodies, so the app keeps its body pages and picks.
const EFFECT_BLOCK_OPS: [&str; 9] = [
    "AddMegastructure",
    "MoveMegastructure",
    "RemoveMegastructure",
    "RestoreEntities",
    "AddAmbientObject",
    "MoveAmbientObject",
    "RemoveAmbientObject",
    "AddSystemModifier",
    "RemoveSystemModifier",
];

/// An op that rereads a save's details in place keeps them built, and they equal a fresh
/// build after its apply. An op that writes only a scenario system's `effect` block keeps
/// that system's bodies. Undo and redo stale the systems the apply did, and read back the
/// details from before and after it.
#[test]
fn an_op_stales_details_and_reclassifies_exactly_where_it_changes_what_they_come_from() {
    let renamed_in_a_batch = Op::Batch {
        description: sgf_core::message::Message::new("ops.moved")
            .arg("what", "and renamed system 0"),
        ops: vec![
            Op::MoveSystem {
                system: 0,
                x: -150.0,
                y: 60.0,
            },
            Op::RenameSystem {
                system: 0,
                name: "Renamed".to_owned(),
            },
        ],
    };
    let cases = one_of_each()
        .into_iter()
        .flat_map(|example| {
            let open_save = example.open_save;
            let save = example.save.map(|op| (open_save(), op));
            let scenario = example.scenario.map(|op| (examples::scenario(), op));
            save.into_iter().chain(scenario)
        })
        .chain([(examples::scenario(), renamed_in_a_batch)]);
    for (session, op) in cases {
        let op_name = op.name();
        let name = format!("{op_name} on a {:?}", session.kind());
        let in_place =
            session.kind() == DocumentKind::Save && op.reach().details == DetailsReach::InPlace;
        let mut session = common::warm(session);
        let before = session.graph().clone();
        let before_raw = raw_details(&session);
        let before_placed = placements(&session);
        let result = session
            .apply_inverse(op)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(
            !in_place || session.built_details().is_some(),
            "{name}: the apply dropped the details"
        );
        let applied_raw = raw_details(&session);
        let mut changed: BTreeSet<u32> = details_changed(&before, session.graph())
            .into_iter()
            .collect();
        changed.extend(raw_details_changed(&before_raw, &applied_raw));
        let applied_placed = placements(&session);
        changed.extend(
            before_placed
                .keys()
                .chain(applied_placed.keys())
                .filter(|id| before_placed.get(id) != applied_placed.get(id)),
        );
        assert_eq!(
            result.details_stale,
            changed.into_iter().collect::<Vec<_>>(),
            "{name}: details stale"
        );
        let keeps = session.kind() == DocumentKind::Scenario
            && EFFECT_BLOCK_OPS.contains(&op_name)
            && !result.details_stale.is_empty();
        assert_eq!(result.keeps_bodies, keeps, "{name}: keeps bodies");
        let reclassified = every_id(&before, session.graph())
            .into_iter()
            .any(|id| classification(&before, id) != classification(session.graph(), id));
        assert_eq!(result.reclassifies, reclassified, "{name}: reclassifies");
        let edit = session.edit_result(result.clone());
        assert_eq!(
            edit.details_stale, result.details_stale,
            "{name}: reaches the app"
        );
        assert_eq!(
            edit.reclassifies, result.reclassifies,
            "{name}: reaches the app"
        );
        assert_eq!(
            edit.keeps_bodies, result.keeps_bodies,
            "{name}: reaches the app"
        );
        if in_place {
            assert!(!result.details_stale.is_empty(), "{name} names no system");
            assert_eq!(applied_raw, fresh_details(&session), "{name}: the apply");
            let read = [&before_raw, &applied_raw];
            assert_undo_and_redo_read(&mut session, &name, &result.details_stale, read);
        }
    }
}

/// `session`, an in-place op just applied, undone and redone: each keeps the details
/// built, stales `stale` again, and reads back the details from before and after the apply.
fn assert_undo_and_redo_read(
    session: &mut Session,
    name: &str,
    stale: &[u32],
    [before, applied]: [&BTreeMap<u32, RawSystemDetails>; 2],
) {
    let undone = session.undo().expect("undo").expect("something to undo");
    assert_eq!(
        undone.details_stale, stale,
        "{name}: the undo's stale systems"
    );
    assert!(
        session.built_details().is_some(),
        "{name}: the undo dropped the details"
    );
    assert_eq!(&raw_details(session), before, "{name}: the undo");
    let redone = session.redo().expect("redo").expect("something to redo");
    assert_eq!(
        redone.details_stale, stale,
        "{name}: the redo's stale systems"
    );
    assert!(
        session.built_details().is_some(),
        "{name}: the redo dropped the details"
    );
    assert_eq!(&raw_details(session), applied, "{name}: the redo");
}

/// A scenario system's details come from its initializer, so the three ops that write one
/// stale them and the app refetches; nothing else does.
#[test]
fn the_ops_that_write_an_initializer_stale_the_systems_details() {
    let mut session = GRAMMAR.open();

    let set = session
        .apply_inverse(Op::SetInitializer {
            system: 16,
            initializer: Some("sol_system_initializer".into()),
        })
        .expect("set the initializer");
    assert_eq!(set.details_stale, [16]);
    assert_eq!(
        session.edit_result(set).details_stale,
        [16],
        "and it reaches the app"
    );

    let added = session
        .apply_inverse(Op::AddSystem {
            system: Some(77),
            x: 10.0,
            y: 10.0,
            name: Some("Fresh".into()),
            initializer: Some("basic_init_01".into()),
            spawn_weight: None,
            spawn_script: None,
        })
        .expect("add a system");
    assert_eq!(added.details_stale, [77]);

    let removed = session
        .apply_inverse(Op::RemoveSystem { system: 16 })
        .expect("remove system 16");
    assert_eq!(
        removed.details_stale,
        [16],
        "the lanes it took with it name no system of their own"
    );

    let undone = session.undo().expect("undo").expect("something to undo");
    assert_eq!(undone.details_stale, [16]);
    let redone = session.redo().expect("redo").expect("something to redo");
    assert_eq!(redone.details_stale, [16]);

    let moved = session
        .apply_inverse(Op::MoveSystem {
            system: 2,
            x: 1.0,
            y: 2.0,
        })
        .expect("move");
    assert!(
        moved.details_stale.is_empty(),
        "a move leaves the initializer alone"
    );
    let named = session
        .apply_inverse(Op::RenameSystem {
            system: 2,
            name: "Renamed".into(),
        })
        .expect("rename");
    assert!(named.details_stale.is_empty());
}

/// Every op that writes whole entries is refused on the 3.4 sample, with nothing written,
/// and no other op is refused for its version but `DeleteSystem`, which needs 4.6, and the
/// survey ops, which need the list 3.10 brought in. The
/// capabilities of those ops are off there.
#[test]
fn a_save_before_stellaris_4_refuses_the_ops_that_write_whole_entries() {
    for example in one_of_each() {
        let Some(op) = example.save else {
            continue;
        };
        let name = op.name();
        let mut session = common::open_3_4();
        let applied = session.apply_inverse(op.clone());
        if op.reach().whole_entries {
            let error = applied.expect_err(name);
            assert!(
                matches!(&error, OpError::VersionTooOld(version) if version.contains("3.4")),
                "{name}: {error:?}"
            );
            assert!(!session.doc().is_dirty(), "{name}");
        } else if let Err(error) = applied {
            let refused = matches!(
                error,
                OpError::VersionTooOld(_)
                    | OpError::UnknownVersion(_)
                    | OpError::VersionBefore { .. }
            );
            let names_its_own = ["DeleteSystem", "SetSurveyed", "SetSurveyedBodies"];
            assert_eq!(refused, names_its_own.contains(&name), "{name}: {error:?}");
        }
    }
    let four = Capabilities::of(common::open().doc());
    assert_eq!(four, Capabilities::of(common::open_4_5().doc()));
    assert_eq!(
        Capabilities::of(common::open_4_6().doc()),
        Capabilities {
            delete_systems: true,
            ..four
        }
    );
    assert_eq!(
        Capabilities::of(common::open_3_4().doc()),
        Capabilities {
            added_systems: false,
            set_system_owner: false,
            edit_fleets: false,
            leader_roster: false,
            remove_pre_ftl: false,
            bulk_add_systems: false,
            nebula_turbulence: false,
            deposits: false,
            geometry: false,
            wormhole_pairs: false,
            planet_moves: false,
            add_bodies: false,
            remove_bodies: false,
            remove_megastructures: false,
            planet_classes: false,
            modifiers: false,
            anomalies: false,
            dig_sites: false,
            surveys: false,
            leader_traits: false,
            orbit_lines: false,
            add_megastructures: MegastructureAdds::None,
            ..four
        }
    );
}

/// A save adds finished megastructure rows, habitats and ring worlds, and a scenario only ruins
/// and ambient objects, which it can also move, and a system's modifiers.
#[test]
fn a_save_adds_megastructure_rows_and_a_scenario_ruins_ambient_objects_and_system_modifiers() {
    let save = Capabilities::of(common::open().doc());
    assert_eq!(save.add_megastructures, MegastructureAdds::Rows);
    assert!(!save.place_structures && !save.ambient_objects && !save.system_modifiers);
    let scenario = Capabilities::of(common::examples::scenario().doc());
    assert_eq!(scenario.add_megastructures, MegastructureAdds::Ruins);
    assert!(scenario.place_structures && scenario.ambient_objects && scenario.system_modifiers);
}

/// Prepare is offered on a scenario, and the multi-edit of several bodies on a save.
#[test]
fn prepare_is_a_scenarios_and_editing_bodies_together_a_saves() {
    let save = Capabilities::of(common::open().doc());
    assert!(save.edit_bodies && !save.prepare);
    let scenario = Capabilities::of(common::examples::scenario().doc());
    assert!(scenario.prepare && !scenario.edit_bodies);
}

/// Planet 588 moved onto 587 in the 4.5 sample overlaps it; adding a planet to Meissa then
/// rebuilds the details, and the overlap stays in every result.
#[test]
fn an_op_that_rebuilds_the_details_keeps_the_overlap_findings() {
    let mut session = common::open_4_5();
    session.warm_details().expect("build details");
    let planet = common::planets(&session, 1)
        .into_iter()
        .find(|p| p.id == 587)
        .expect("planet 587");
    let at = planet.at.expect("587 has a point");
    let centre = (0.0, 0.0);
    session
        .apply_inverse(Op::MoveBody {
            system: 1,
            body: 588,
            radius: geometry::drawn_radius(at, centre, planet.orbit),
            angle: geometry::angle_about(centre, at),
        })
        .expect("move 588 onto 587");
    let overlaps = |issues: &[Issue]| common::coded(issues, IssueCode::BodiesOverlap).len();

    let added = session
        .apply_inverse(examples::meissa_v())
        .expect("add Meissa V");
    assert_eq!(overlaps(&added.issues), 1, "{:?}", added.issues);
    let undone = session.undo().expect("undo").expect("something to undo");
    assert_eq!(overlaps(&undone.issues), 1, "{:?}", undone.issues);
    let redone = session.redo().expect("redo").expect("something to redo");
    assert_eq!(overlaps(&redone.issues), 1, "{:?}", redone.issues);
}
