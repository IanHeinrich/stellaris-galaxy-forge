//! The examples of the ops on the map: lanes, nebulae, systems, wormholes, fleets, flags and settings.
use sgf_core::ops::{EventTargetOf, FlagHolder, GalaxySetting, Op, SystemHeight};
use sgf_core::projections::galaxy::LGateOutcome;

use super::{Example, moved, pair};
use crate::common::NEW_NEBULA;

pub(super) fn examples() -> Vec<Example> {
    vec![
        Example::both(Op::MoveSystem {
            system: 0,
            x: -150.0,
            y: 60.0,
        }),
        Example::each(
            Op::AddLane {
                a: 0,
                b: 1,
                bridge: true,
            },
            Op::AddLane {
                a: 0,
                b: 1,
                bridge: false,
            },
        ),
        Example::each(
            Op::AddLanes {
                from: 789,
                to: vec![(790, false), (0, true)],
            },
            Op::AddLanes {
                from: 0,
                to: vec![(1, false), (2, false)],
            },
        ),
        Example::each(
            Op::RemoveLane { a: 0, b: 752 },
            Op::RemoveLane { a: 0, b: 5 },
        ),
        Example::each(
            Op::RemoveLanes {
                from: 0,
                to: vec![752, 200],
            },
            Op::RemoveLanes {
                from: 0,
                to: vec![5, 6],
            },
        ),
        Example::each(
            Op::IsolateSystem { system: 0 },
            Op::IsolateSystem { system: 3 },
        ),
        Example::each(
            Op::MoveSystems {
                moves: vec![moved(0, -134.22, 67.36), moved(86, -143.47, 40.99)],
            },
            Op::MoveSystems {
                moves: vec![moved(0, 5.0, 125.0), moved(1, 115.0, 45.0)],
            },
        ),
        Example::each(
            Op::SwapSystems {
                system: 0,
                with: 86,
            },
            Op::SwapSystems {
                system: 10,
                with: 4,
            },
        ),
        Example::each(
            Op::AddLanePairs {
                lanes: vec![
                    pair(789, 790, false),
                    pair(789, 0, true),
                    pair(1, 790, false),
                ],
            },
            Op::AddLanePairs {
                lanes: vec![pair(0, 1, false), pair(2, 3, false)],
            },
        ),
        Example::each(
            Op::RemoveLanePairs {
                lanes: vec![(0, 752), (86, 112)],
            },
            Op::RemoveLanePairs {
                lanes: vec![(0, 5), (3, 9)],
            },
        ),
        Example::each(
            Op::IsolateSystems {
                systems: vec![0, 86],
            },
            Op::IsolateSystems {
                systems: vec![3, 11],
            },
        ),
        Example::save(Op::NormaliseLaneLength { a: 788, b: 760 }),
        Example::save(Op::NormaliseLaneLengths { systems: vec![786] }),
        Example::each(
            Op::MoveNebula {
                index: 0,
                x: 0.0,
                y: 0.0,
            },
            Op::MoveNebula {
                index: 0,
                x: 20.0,
                y: 100.0,
            },
        ),
        Example::each(
            Op::AddNebula {
                x: NEW_NEBULA.0,
                y: NEW_NEBULA.1,
                radius: NEW_NEBULA.2,
                name: Some("SGF_Test_Nebula".to_owned()),
            },
            Op::AddNebula {
                x: 150.0,
                y: -30.0,
                radius: 20.0,
                name: Some("Test Cloud".to_owned()),
            },
        ),
        Example::both(Op::RemoveNebula { index: 0 }),
        Example::both(Op::SetNebulaRadius {
            index: 0,
            radius: 45.0,
        }),
        Example::both(Op::RenameNebula {
            index: 0,
            name: "Sgf_Test_Cloud".to_owned(),
        }),
        Example::each(
            Op::RotateSystems {
                systems: vec![438, 623, 164],
                pivot: (66.15, -136.85),
                degrees: 45.0,
                nebulae: true,
            },
            Op::RotateSystems {
                systems: vec![0, 1],
                pivot: (0.0, 0.0),
                degrees: 45.0,
                nebulae: true,
            },
        ),
        Example::each_added(
            Op::RemoveSystem { system: 791 },
            Op::RemoveSystem { system: 10 },
        ),
        Example::each_added(
            Op::RemoveSystems { systems: vec![791] },
            Op::RemoveSystems {
                systems: vec![10, 11],
            },
        ),
        Example::save_4_6(Op::DeleteSystem { system: 516 }),
        Example::save(Op::SetSystemOwner {
            system: 718,
            country: Some(1),
        }),
        Example::each_added(
            Op::RenameSystem {
                system: 791,
                name: "Sgf_Renamed".to_owned(),
            },
            Op::RenameSystem {
                system: 10,
                name: "Renamed".to_owned(),
            },
        ),
        Example::save(Op::SetLGateOutcome {
            outcome: LGateOutcome::LDrakes,
        }),
        Example::save(Op::SetGalaxySetting {
            setting: GalaxySetting::Difficulty("cadet".to_owned()),
        }),
        Example::save_4_5(Op::SetDate {
            date: "2301.03.25".parse().expect("a date"),
        }),
        Example::save(Op::AddSystemFromSpec {
            spec: crate::common::spec::dorellion(),
        }),
        Example::added(Op::ReplaceSystemFromSpec {
            system: 791,
            spec: crate::common::spec::rerolled(crate::common::spec::dorellion()),
        }),
        Example::save(Op::SetNebulaTurbulent {
            nebula: 0,
            turbulent: true,
        }),
        Example::save_4_5(Op::MoveWormhole {
            wormhole: 1,
            radius: 300.0,
            angle: 45.0,
        }),
        Example::save_4_5(Op::AddWormholePair {
            a: 1,
            b: 140,
            at: None,
        }),
        Example::save_4_5(Op::RemoveWormholePair { a: 489, b: 152 }),
        Example::save_4_6(Op::MoveFleet {
            fleet: 170,
            system: 56,
            at: (40.0, 0.0),
            body: None,
        }),
        Example::save_4_6(Op::DeleteFleet { fleet: 170 }),
        Example::save(Op::AddEventTarget {
            name: "sgf_other_target".to_owned(),
            target: EventTargetOf::Body { body: 749 },
        }),
        Example::save(Op::AddFlag {
            holder: FlagHolder::Body { body: 749 },
            name: "sgf_example_flag".to_owned(),
        }),
        Example::save(Op::RemoveFlag {
            holder: FlagHolder::Galaxy,
            name: "game_started".to_owned(),
        }),
        Example::save(Op::SetSystemHeights {
            heights: vec![SystemHeight {
                system: 0,
                height: Some(10.0),
            }],
        }),
    ]
}
