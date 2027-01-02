//! The examples of the ops only a scenario takes.
use sgf_core::format::scenario::FeLinkFlags;
use sgf_core::format::scenario::placed::ambient_object_id;
use sgf_core::ops::Op;

use super::{Example, PLACING_SYSTEM, seat};
use crate::common::brush::new_system;

/// The ambient object [`PLACING_SYSTEM`]'s `effect` block places.
fn placing_ambient_object() -> u32 {
    ambient_object_id(PLACING_SYSTEM, 0).expect("an id")
}

pub(super) fn examples() -> Vec<Example> {
    vec![
        Example::scenario(Op::AddSystem {
            system: None,
            x: 200.0,
            y: 200.0,
            name: Some("Fresh".to_owned()),
            initializer: Some("basic_init_01".to_owned()),
            spawn_weight: None,
            spawn_script: None,
        }),
        Example::scenario(Op::AddSystems {
            systems: vec![new_system(20, 200.0, 200.0), new_system(21, 210.0, 200.0)],
        }),
        Example::scenario(Op::SetInitializer {
            system: 10,
            initializer: Some("misc_system_init_01".to_owned()),
        }),
        Example::scenario(Op::SetHeaderField {
            key: "name".to_owned(),
            value: Some("\"Renamed Reach\"".to_owned()),
        }),
        Example::scenario(Op::SetHeaderKeys {
            entries: vec![
                ("priority".to_owned(), "11".to_owned()),
                ("crisis_strength".to_owned(), "1.5".to_owned()),
            ],
        }),
        Example::scenario(Op::SetHeaderList {
            key: "supports_shape".to_owned(),
            values: vec!["elliptical".to_owned(), "ring".to_owned()],
        }),
        Example::scenario(Op::SetSpawnWeight {
            system: 10,
            base: Some(5.0),
        }),
        Example::scenario(Op::SetSpawnScript {
            system: 10,
            script: seat(1),
        }),
        Example::scenario(Op::SetFeZone {
            system: 9,
            zone: None,
        }),
        Example::scenario(Op::SetWormholePair {
            a: 10,
            b: 11,
            pair: Some(3),
        }),
        Example::scenario(Op::SetWormholeEnds {
            entries: vec![(7, None)],
        }),
        Example::scenario(Op::SetFeLinks {
            anchor: 9,
            linked: vec![10],
        }),
        Example::scenario(Op::SetFeLinkFlags {
            entries: vec![(
                10,
                FeLinkFlags {
                    custom: true,
                    id: Some(5),
                    to: vec![],
                },
            )],
        }),
        Example::scenario(Op::SetHomeSystem {
            system: 10,
            home: true,
        }),
        Example::scenario(Op::PreventLane { a: 0, b: 1 }),
        Example::scenario(Op::AllowLane { a: 10, b: 12 }),
        Example::scenario(Op::AddAmbientObject {
            system: 10,
            kind: "derelict_ship_object".to_owned(),
            x: 0.0,
            y: 25.0,
        }),
        Example::scenario(Op::MoveAmbientObject {
            ambient_object: placing_ambient_object(),
            x: 0.0,
            y: -30.0,
        }),
        Example::scenario(Op::RemoveAmbientObject {
            ambient_object: placing_ambient_object(),
        }),
        Example::scenario(Op::AddSystemModifier {
            system: 10,
            modifier: "pulsar_radiation".to_owned(),
        }),
        Example::scenario(Op::RemoveSystemModifier {
            system: PLACING_SYSTEM,
            modifier: "pulsar_radiation".to_owned(),
        }),
    ]
}
