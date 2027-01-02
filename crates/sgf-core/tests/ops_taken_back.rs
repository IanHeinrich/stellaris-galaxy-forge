//! Each edit taken back the way a player would, with another edit and not with undo: an add
//! by its removal, a removal by an add, a change by setting the old value again.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use sgf_core::format::scenario::FeLinkFlags;
use sgf_core::ops::{
    GalaxySetting, LanePair, MegastructurePlace, NewMegastructure, NewSystem, Op, SystemHeight,
    SystemMove,
};
use sgf_core::projections::galaxy::LGateOutcome;
use sgf_core::session::{OpResult, Session};
use sgf_core::views::DocumentKind;

use crate::common;
use crate::ops_taken_back_bodies as bodies;
use common::clouds::diff_by_system;
use common::diff::assert_fresh;
use common::examples::{self, PLACING_SYSTEM, one_of_each};
use common::references::assert_consistent;
use common::{current, from_text, holds, spec};

const TURBULENCE_LOST: &str = "a system joins a nebula calm: two lose turbulent_nebula, and \
                               every member gets a new cloud";

/// How the edit of an example is taken back.
pub enum Back {
    /// By these edits, and the document is then as it was.
    Exactly(Vec<Op>),
    /// By these edits, and the document is then as it was but for what the text says, which
    /// the snapshot shows.
    But(&'static str, Vec<Op>),
    /// By undo alone, for this reason.
    Undo(&'static str),
}

use Back::{But, Exactly, Undo};

/// The lanes of `system` as the add takes them.
fn lanes(opened: &Session, system: u32) -> Vec<(u32, bool)> {
    let lanes = &opened.graph().systems[&system].lanes;
    lanes.iter().map(|lane| (lane.to, lane.bridge)).collect()
}

/// The lanes `ends` as the add takes them, as `opened` has them.
fn pairs(opened: &Session, ends: impl IntoIterator<Item = (u32, u32)>) -> Op {
    let pair = |(a, b)| {
        let bridge = opened.graph().lane(a, b).expect("a lane").bridge;
        LanePair { a, b, bridge }
    };
    Op::AddLanePairs {
        lanes: ends.into_iter().map(pair).collect(),
    }
}

/// Where `system` stands in `opened`.
fn stood(opened: &Session, system: u32) -> SystemMove {
    let node = &opened.graph().systems[&system];
    SystemMove {
        system,
        x: node.x,
        y: node.y,
    }
}

const LANES_LAST: &str = "a new lane goes last";
const NEW_STATEMENTS: &str = "a new system, lane and prevented lane each go last";

/// What takes back `op`, which [`one_of_each`] applies to `opened` with `result`.
fn back(op: &Op, opened: &Session, result: &OpResult) -> Back {
    let save = opened.kind() == DocumentKind::Save;
    let graph = opened.graph();
    match op.clone() {
        Op::MoveSystem { system, .. } => {
            let SystemMove { system, x, y } = stood(opened, system);
            Exactly(vec![Op::MoveSystem { system, x, y }])
        }
        Op::MoveSystems { moves } => {
            let moves = moves.iter().map(|each| stood(opened, each.system));
            Exactly(vec![Op::MoveSystems {
                moves: moves.collect(),
            }])
        }
        Op::SwapSystems { .. } => Exactly(vec![op.clone()]),
        Op::RotateSystems {
            systems,
            pivot,
            degrees,
            nebulae,
        } => {
            let back = vec![Op::RotateSystems {
                systems,
                pivot,
                degrees: -degrees,
                nebulae,
            }];
            if save {
                Exactly(back)
            } else {
                But("a turned position is rounded to five decimals", back)
            }
        }
        Op::AddLane { a, b, .. } => Exactly(vec![Op::RemoveLane { a, b }]),
        Op::AddLanes { from, to } => Exactly(vec![Op::RemoveLanes {
            from,
            to: to.iter().map(|(to, _)| *to).collect(),
        }]),
        Op::AddLanePairs { lanes } => Exactly(vec![Op::RemoveLanePairs {
            lanes: lanes.iter().map(|lane| (lane.a, lane.b)).collect(),
        }]),
        Op::RemoveLane { a, b } => {
            let bridge = graph.lane(a, b).expect("the lane").bridge;
            But(LANES_LAST, vec![Op::AddLane { a, b, bridge }])
        }
        Op::RemoveLanes { from, to } => But(
            LANES_LAST,
            vec![Op::AddLanes {
                from,
                to: lanes(opened, from)
                    .into_iter()
                    .filter(|(other, _)| to.contains(other))
                    .collect(),
            }],
        ),
        Op::IsolateSystem { system } => But(
            LANES_LAST,
            vec![Op::AddLanes {
                from: system,
                to: lanes(opened, system),
            }],
        ),
        Op::RemoveLanePairs { lanes } => But(LANES_LAST, vec![pairs(opened, lanes)]),
        Op::IsolateSystems { systems } => {
            let [one, other] = systems[..] else {
                panic!("two systems: {systems:?}")
            };
            let from = |system: u32| {
                lanes(opened, system)
                    .into_iter()
                    .map(move |to| (system, to.0))
            };
            let ends = from(one).chain(from(other).filter(|end| end.1 != one));
            But(LANES_LAST, vec![pairs(opened, ends)])
        }
        Op::PreventLane { a, b } => Exactly(vec![Op::AllowLane { a, b }]),
        Op::AllowLane { a, b } => But(LANES_LAST, vec![Op::PreventLane { a, b }]),
        Op::NormaliseLaneLength { .. } | Op::NormaliseLaneLengths { .. } => {
            Undo("no edit sets a length by hand")
        }
        Op::MoveNebula { index, .. } => {
            let nebula = &graph.nebulae[index];
            let (x, y) = (nebula.x, nebula.y);
            let back = vec![Op::MoveNebula { index, x, y }];
            if save {
                But(TURBULENCE_LOST, back)
            } else {
                Exactly(back)
            }
        }
        Op::AddNebula { .. } => Exactly(vec![Op::RemoveNebula {
            index: graph.nebulae.len(),
        }]),
        Op::RemoveNebula { index } => {
            let nebula = &graph.nebulae[index];
            But(
                "a new nebula goes last in the section and is calm: two systems lose turbulent_nebula and \
                 every member gets a new cloud",
                vec![Op::AddNebula {
                    x: nebula.x,
                    y: nebula.y,
                    radius: nebula.radius,
                    name: Some(nebula.name.key.clone()),
                }],
            )
        }
        Op::SetNebulaRadius { index, .. } => Exactly(vec![Op::SetNebulaRadius {
            index,
            radius: graph.nebulae[index].radius,
        }]),
        Op::RenameNebula { index, .. } => Exactly(vec![Op::RenameNebula {
            index,
            name: graph.nebulae[index].name.key.clone(),
        }]),
        Op::SetNebulaTurbulent { nebula, turbulent } => But(
            "two of the systems were turbulent before, and each cloud becomes its star's first calm one",
            vec![Op::SetNebulaTurbulent {
                nebula,
                turbulent: !turbulent,
            }],
        ),
        Op::AddSystem { .. } | Op::AddSystemFromSpec { .. } => Exactly(vec![Op::RemoveSystem {
            system: result.created.systems[0],
        }]),
        Op::AddSystems { .. } => Exactly(vec![Op::RemoveSystems {
            systems: result.created.systems.clone(),
        }]),
        Op::RemoveSystem { .. } | Op::RemoveSystems { .. } if save => {
            Exactly(vec![Op::AddSystemFromSpec {
                spec: spec::dorellion(),
            }])
        }
        Op::RemoveSystem { system } => But(
            NEW_STATEMENTS,
            vec![
                Op::AddSystem {
                    system: Some(system),
                    x: 150.0,
                    y: -30.0,
                    name: Some("Void".to_owned()),
                    initializer: None,
                    spawn_weight: None,
                    spawn_script: None,
                },
                Op::PreventLane { a: 10, b: 12 },
                Op::AddLanes {
                    from: system,
                    to: lanes(opened, system),
                },
            ],
        ),
        Op::RemoveSystems { .. } => But(
            NEW_STATEMENTS,
            vec![
                Op::AddSystems {
                    systems: vec![
                        NewSystem {
                            name: Some("Void".to_owned()),
                            ..common::brush::new_system(10, 150.0, -30.0)
                        },
                        common::brush::new_system(11, -150.0, -30.0),
                    ],
                },
                ruin_at(PLACING_SYSTEM, 0.0, -60.0),
                Op::AddAmbientObject {
                    system: PLACING_SYSTEM,
                    kind: "derelict_ship_object".to_owned(),
                    x: -30.0,
                    y: 0.0,
                },
                Op::AddSystemModifier {
                    system: PLACING_SYSTEM,
                    modifier: "pulsar_radiation".to_owned(),
                },
                Op::PreventLane { a: 10, b: 12 },
                Op::AddLanes {
                    from: 10,
                    to: lanes(opened, 10),
                },
                Op::AddLanes {
                    from: 11,
                    to: lanes(opened, 11),
                },
            ],
        ),
        Op::ReplaceSystemFromSpec { system, .. } => Exactly(vec![Op::ReplaceSystemFromSpec {
            system,
            spec: spec::dorellion(),
        }]),
        Op::RenameSystem { system, .. } => Exactly(vec![Op::RenameSystem {
            system,
            name: graph.systems[&system].name.key.clone(),
        }]),
        Op::SetSystemHeights { heights } => Exactly(vec![Op::SetSystemHeights {
            heights: heights
                .iter()
                .map(|each| SystemHeight {
                    system: each.system,
                    height: graph.systems[&each.system].height,
                })
                .collect(),
        }]),
        Op::SetSystemOwner { system, .. } => But(
            "what an empire gains goes last in its lists",
            vec![Op::SetSystemOwner {
                system,
                country: graph.systems[&system].owner,
            }],
        ),
        Op::SetInitializer { system, .. } => Exactly(vec![Op::SetInitializer {
            system,
            initializer: None,
        }]),
        Op::SetHeaderField { key, .. } => Exactly(vec![Op::SetHeaderField {
            key,
            value: Some("\"Painted Reach\"".to_owned()),
        }]),
        Op::SetHeaderKeys { .. } => Exactly(vec![Op::SetHeaderKeys {
            entries: vec![
                ("priority".to_owned(), "10".to_owned()),
                ("crisis_strength".to_owned(), "0.5".to_owned()),
            ],
        }]),
        Op::SetHeaderList { key, .. } => Exactly(vec![Op::SetHeaderList {
            key,
            values: common::names(&[
                "elliptical",
                "spiral_2",
                "spiral_3",
                "spiral_4",
                "spiral_6",
                "ring",
                "bar",
                "cartwheel",
                "cluster",
                "starburst",
            ]),
        }]),
        Op::SetSpawnWeight { system, .. } => {
            Exactly(vec![Op::SetSpawnWeight { system, base: None }])
        }
        Op::SetSpawnScript { system, .. } => Exactly(vec![
            Op::SetSpawnScript {
                system,
                script: None,
            },
            Op::SetInitializer {
                system,
                initializer: None,
            },
        ]),
        Op::SetFeZone { system, .. } => Exactly(vec![Op::SetFeZone {
            system,
            zone: graph.systems[&system].fe_zone.clone(),
        }]),
        Op::SetWormholePair { a, b, .. } => Exactly(vec![Op::SetWormholePair { a, b, pair: None }]),
        Op::SetWormholeEnds { .. } => Exactly(vec![Op::SetWormholePair {
            a: 7,
            b: 8,
            pair: Some(1),
        }]),
        Op::SetFeLinks { .. } => Exactly(vec![Op::SetFeLinkFlags {
            entries: vec![(9, FeLinkFlags::default()), (10, FeLinkFlags::default())],
        }]),
        Op::SetFeLinkFlags { .. } => Exactly(vec![Op::SetFeLinkFlags {
            entries: vec![(10, FeLinkFlags::default())],
        }]),
        Op::SetHomeSystem { system, home } => Exactly(vec![Op::SetHomeSystem {
            system,
            home: !home,
        }]),
        Op::SetLGateOutcome { .. } => Exactly(vec![Op::SetLGateOutcome {
            outcome: LGateOutcome::Empty,
        }]),
        Op::SetGalaxySetting { .. } => Exactly(vec![Op::SetGalaxySetting {
            setting: GalaxySetting::Difficulty("commodore".to_owned()),
        }]),
        Op::SetDate { .. } => Exactly(vec![Op::SetDate {
            date: "2201.03.25".parse().expect("a date"),
        }]),
        Op::SetStarClass { .. }
        | Op::SetBodySize { .. }
        | Op::AddBodyModifier { .. }
        | Op::RemoveBodyModifier { .. }
        | Op::AddAnomaly { .. }
        | Op::RemoveAnomaly { .. }
        | Op::SetSurveyed { .. }
        | Op::SetSurveyedBodies { .. }
        | Op::SetEmpireMapColors { .. }
        | Op::SetEmpireFlag { .. }
        | Op::RenameEmpire { .. }
        | Op::SetStoredResource { .. }
        | Op::SetTechnologies { .. }
        | Op::SetCurrentResearch { .. }
        | Op::SetStoredResearch { .. }
        | Op::SetTechnologyOnOffer { .. }
        | Op::AddRelic { .. }
        | Op::RemoveRelic { .. }
        | Op::MoveRelic { .. }
        | Op::RemoveTruce { .. }
        | Op::SetOverlord { .. }
        | Op::DeleteWar { .. }
        | Op::RemoveFromWar { .. }
        | Op::AddToFederation { .. }
        | Op::RemoveFromFederation { .. }
        | Op::SetFederationPresident { .. }
        | Op::SetLeaderLevel { .. }
        | Op::SetLeaderAge { .. }
        | Op::SetLeaderTier { .. }
        | Op::SetLeaderImmortal { .. }
        | Op::RenameLeader { .. }
        | Op::SetPreFtlAge { .. }
        | Op::SetEmpireEthics { .. }
        | Op::AddCivic { .. }
        | Op::RemoveCivic { .. }
        | Op::AddLeaderTrait { .. }
        | Op::RemoveLeaderTrait { .. }
        | Op::AddSpeciesTrait { .. }
        | Op::RemoveSpeciesTrait { .. }
        | Op::AddLeader { .. }
        | Op::AddParagon { .. }
        | Op::SetLeaderEmpire { .. }
        | Op::AddDeposit { .. }
        | Op::RemoveDeposit { .. }
        | Op::AddOrbitalLine { .. }
        | Op::RemoveOrbitalLine { .. }
        | Op::MoveBody { .. }
        | Op::SetBodyParent { .. }
        | Op::MoveBodyToSystem { .. }
        | Op::MoveWormhole { .. }
        | Op::AddWormholePair { .. }
        | Op::RemoveWormholePair { .. }
        | Op::SetBodyRing { .. }
        | Op::SetBodyModel { .. }
        | Op::SetBodyLandscape { .. }
        | Op::SetBodyClass { .. }
        | Op::RenameBody { .. }
        | Op::AddBelt { .. }
        | Op::RemoveBelt { .. }
        | Op::SetBeltRadius { .. }
        | Op::SetBeltKind { .. }
        | Op::SetInnerRadius { .. }
        | Op::MoveFleet { .. }
        | Op::AddBody { .. }
        | Op::AddHabitat { .. }
        | Op::AddRingWorld { .. }
        | Op::AddDigSite { .. }
        | Op::RemoveDigSite { .. }
        | Op::AddFlag { .. }
        | Op::RemoveFlag { .. }
        | Op::AddPrecursor { .. }
        | Op::RemovePrecursor { .. } => bodies::back(op, opened, result),
        Op::AddMegastructure { .. } => Exactly(vec![Op::RemoveMegastructure {
            megastructure: result.created.megastructures[0],
        }]),
        Op::RemoveMegastructure { .. } if save => Exactly(vec![examples::sol_nexus()]),
        Op::RemoveMegastructure { .. } => But(
            "a new statement goes last in the effect block",
            vec![ruin_at(PLACING_SYSTEM, 0.0, -60.0)],
        ),
        Op::MoveMegastructure { megastructure, .. } => Exactly(vec![Op::MoveMegastructure {
            megastructure,
            at: if save {
                MegastructurePlace::Body { body: 936 }
            } else {
                MegastructurePlace::Free { x: 0.0, y: -60.0 }
            },
            marks: Default::default(),
        }]),
        Op::SetMegastructureType {
            megastructure,
            kinds,
            marks,
            from,
            to,
            ..
        } => Exactly(vec![Op::SetMegastructureType {
            megastructure,
            kind: "orbital_ring_ruined".to_owned(),
            kinds,
            marks,
            from: to,
            to: from,
        }]),
        Op::AddAmbientObject { .. } => Exactly(vec![Op::RemoveAmbientObject {
            ambient_object: result.created.ambient_objects[0],
        }]),
        Op::MoveAmbientObject { ambient_object, .. } => Exactly(vec![Op::MoveAmbientObject {
            ambient_object,
            x: -30.0,
            y: 0.0,
        }]),
        Op::RemoveAmbientObject { .. } => But(
            "a new statement goes last in the effect block",
            vec![Op::AddAmbientObject {
                system: PLACING_SYSTEM,
                kind: "derelict_ship_object".to_owned(),
                x: -30.0,
                y: 0.0,
            }],
        ),
        Op::AddSystemModifier { system, modifier } => {
            Exactly(vec![Op::RemoveSystemModifier { system, modifier }])
        }
        Op::RemoveSystemModifier { system, modifier } => {
            Exactly(vec![Op::AddSystemModifier { system, modifier }])
        }
        Op::Batch { ops, .. } => {
            let Op::RemoveLane { a, b } = ops[1] else {
                panic!("the batch cuts a lane: {ops:?}")
            };
            let SystemMove { system, x, y } = stood(opened, a);
            let bridge = false;
            But(
                LANES_LAST,
                vec![
                    Op::AddLane { a, b, bridge },
                    Op::MoveSystem { system, x, y },
                ],
            )
        }
        Op::AddVisitedSystem { .. } | Op::AddVisitedSystems { .. } => {
            Undo("no edit hides a system again")
        }
        Op::AddEventTarget { .. } => Undo("no edit takes a saved event target out"),
        Op::AddGray { .. } => Undo("no edit takes Gray's story back"),
        Op::AddWarInHeaven { .. } => Undo("no edit takes the events of the war back"),
        Op::RecruitLeader { .. } => Undo("no edit puts a hired leader back on offer"),
        Op::RemoveLeader { .. }
        | Op::DeleteSystem { .. }
        | Op::DeletePreFtl { .. }
        | Op::DeleteFleet { .. }
        | Op::DeleteBody { .. }
        | Op::DeleteMegastructure { .. }
        | Op::DeleteRingWorld { .. }
        | Op::RemoveColony { .. } => Undo("what it deletes, no edit makes again"),
    }
}

/// A ruined gateway of `system`, as the scenario's `effect` block places it.
fn ruin_at(system: u32, x: f64, y: f64) -> Op {
    Op::AddMegastructure {
        system,
        spec: NewMegastructure {
            kind: "gateway_ruined".to_owned(),
            at: MegastructurePlace::Free { x, y }.into(),
            ..NewMegastructure::default()
        },
    }
}

/// Apply `op` to `session` and then the edits that take it back, and add to `left` what they
/// leave behind, or why there are none.
fn take_back(name: &str, opened: &Session, op: Op, left: &mut String) {
    let what = format!("{name} ({:?})", opened.kind());
    let mut session = opened.clone();
    let result = (session.apply(op.clone())).unwrap_or_else(|e| panic!("{what}: {e}"));
    let (why, edits) = match back(&op, opened, &result) {
        Exactly(edits) => (None, edits),
        But(why, edits) => (Some(why), edits),
        Undo(why) => {
            writeln!(left, "## {what}: undone only, since {why}\n").unwrap();
            return;
        }
    };
    apply_back(&what, opened, session, why, edits, left);
}

/// Apply `edits`, which take back what `session` has beyond `opened` but for `why`.
fn apply_back(
    what: &str,
    opened: &Session,
    mut session: Session,
    why: Option<&str>,
    edits: Vec<Op>,
    left: &mut String,
) {
    for edit in edits {
        let sent = format!("{edit:?}");
        (session.apply(edit)).unwrap_or_else(|e| panic!("{what}: {sent}: {e}"));
    }
    assert_fresh(&session, what);
    assert_consistent(&session, what);
    let before = current(opened);
    let same = holds(&session, &before) && session.doc().meta() == opened.doc().meta();
    let Some(why) = why else {
        assert!(same, "{what}: {}", difference(&before, &session));
        return;
    };
    assert!(!same, "{what} is taken back exactly, so say so");
    writeln!(
        left,
        "## {what}: {why}\n\n{}",
        difference(&before, &session)
    )
    .unwrap();
}

/// What `session` holds beside `before`.
fn difference(before: &[u8], session: &Session) -> String {
    let after = current(session);
    diff_by_system(
        &String::from_utf8_lossy(before),
        &String::from_utf8_lossy(&after),
    )
}

#[test]
fn every_edit_is_taken_back_by_the_edits_a_player_makes() {
    let mut left = String::new();
    for example in one_of_each() {
        if let Some(op) = example.save.clone() {
            take_back(example.name(), &(example.open_save)(), op, &mut left);
        }
        if let Some(op) = example.scenario.clone() {
            take_back(example.name(), &examples::scenario(), op, &mut left);
        }
    }
    common::snapshot("what_is_left", &left);
}

/// `gamestate` without the dead rows of its tables, so that each new row goes past the last. A
/// system's stays, because no system takes a dead one's id.
fn without_dead_rows(gamestate: &str) -> String {
    let mut section = "";
    let mut out = String::with_capacity(gamestate.len());
    for line in gamestate.split_inclusive('\n') {
        if line.starts_with(|c: char| c.is_ascii_lowercase()) {
            section = line.split('=').next().expect("a key");
        }
        let dead = line.trim().strip_suffix("=none");
        let dead = dead.is_some_and(|id| id.parse::<u32>().is_ok());
        if !dead || section == "galactic_object" {
            out.push_str(line);
        }
    }
    out
}

/// The samples' tables have dead rows, whose places new rows take. With none, a new row goes last,
/// and the edit that takes it out leaves the table as it was.
#[test]
fn an_edit_is_taken_back_in_a_save_with_no_dead_rows() {
    let mut opened: BTreeMap<usize, Session> = BTreeMap::new();
    // An address tells two saves apart only while both are held.
    let mut held = Vec::new();
    for example in one_of_each() {
        let (Some(op), None) = (example.save.clone(), example.first) else {
            continue;
        };
        let name = example.name();
        let sample = (example.open_save)();
        let doc = sample.doc();
        let opened = opened.entry(doc.original().as_ptr() as usize);
        let opened = opened.or_insert_with(|| {
            let gamestate = std::str::from_utf8(doc.original()).expect("utf-8");
            from_text(without_dead_rows(gamestate), doc.original_meta().to_vec())
        });
        let mut session = opened.clone();
        let result = (session.apply(op.clone())).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_consistent(&session, name);
        if let Exactly(edits) = back(&op, opened, &result) {
            apply_back(name, opened, session, None, edits, &mut String::new());
        }
        held.push(sample);
    }
}
