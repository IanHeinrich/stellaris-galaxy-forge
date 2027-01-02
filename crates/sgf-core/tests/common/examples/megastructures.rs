//! The examples of the ops on megastructures, habitats and ring worlds.
use sgf_core::format::scenario::placed::{STAR_BODY, ruin_id};
use sgf_core::ops::{MegastructurePlace, NewBypass, NewMegastructure, Op};

use super::{ADDED_MEGASTRUCTURE, Example, PLACING_SYSTEM, chors_ring, sol_habitat};

/// The ruin [`PLACING_SYSTEM`]'s `effect` block places.
fn placing_ruin() -> u32 {
    ruin_id(PLACING_SYSTEM, 0).expect("an id")
}

pub(super) fn examples() -> Vec<Example> {
    vec![
        Example::save_4_5(Op::DeleteMegastructure {
            megastructure: 6,
            dismantle: None,
            marks: Default::default(),
        }),
        Example::save_4_5(Op::DeleteRingWorld {
            system: 203,
            radius: None,
            rings: None,
        }),
        Example::save_4_5(sol_habitat()),
        Example::save_4_5(chors_ring(Some(0))),
        Example::save_4_5(Op::AddMegastructure {
            system: 1,
            spec: NewMegastructure {
                kind: "gateway_final".to_owned(),
                at: MegastructurePlace::Free { x: 0.0, y: -260.0 }.into(),
                bypass: Some(NewBypass {
                    kind: "gateway".to_owned(),
                    active: true,
                }),
                ..NewMegastructure::default()
            },
        })
        .and_scenario(Op::AddMegastructure {
            system: 10,
            spec: NewMegastructure {
                kind: "dyson_sphere_ruined".to_owned(),
                at: MegastructurePlace::Body { body: STAR_BODY }.into(),
                ..NewMegastructure::default()
            },
        }),
        Example::added_megastructure(Op::RemoveMegastructure {
            megastructure: ADDED_MEGASTRUCTURE,
        })
        .and_scenario(Op::RemoveMegastructure {
            megastructure: placing_ruin(),
        }),
        Example::save_4_5(Op::MoveMegastructure {
            megastructure: 4,
            at: MegastructurePlace::Body { body: 933 },
            marks: Default::default(),
        })
        .and_scenario(Op::MoveMegastructure {
            megastructure: placing_ruin(),
            at: MegastructurePlace::Free { x: 40.0, y: 0.0 },
            marks: Default::default(),
        }),
        Example::save_4_5(Op::SetMegastructureType {
            megastructure: 4,
            kind: "orbital_ring_tier_1".to_owned(),
            kinds: vec![
                "orbital_ring_ruined".to_owned(),
                "orbital_ring_tier_1".to_owned(),
            ],
            marks: Default::default(),
            from: Default::default(),
            to: Default::default(),
        }),
    ]
}
