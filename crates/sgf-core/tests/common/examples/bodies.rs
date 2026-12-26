//! The examples of the ops on stars, planets, moons and belts.
use sgf_core::ops::{
    ClassChange, ConvertedDistrict, DistrictChange, Op, Parent, PlanetClassRule, StarBody,
    StructureWorld,
};
use sgf_core::session::Session;

use crate::common::{open, open_4_5, open_4_6};

use super::{Example, meissa_v};

/// The model the game's megastructure gives a Synaptic Lathe.
pub const LATHE_MODEL: &str = "neural_calculator_phase_1_entity";

/// The built world `class` as the install describes it: a ring, whole or shattered, or a habitat.
pub fn built_world(class: &str) -> Option<PlanetClassRule> {
    let (district_set, model) = match class {
        "pc_ringworld_habitable" => ("ring_world", "ringworld_habitable_entity"),
        "pc_shattered_ring_habitable" => ("shattered_ring_world", "ringworld_habitable_entity"),
        "pc_habitat" => ("habitat", "orbital_habitat"),
        "pc_cosmogenesis_world" => ("cosmogenesis_world", "orbital_habitat"),
        _ => return None,
    };
    Some(PlanetClassRule {
        class: class.to_owned(),
        change: ClassChange::Structure(StructureWorld {
            district_set: Some(district_set.to_owned()),
            model: Some(model.to_owned()),
        }),
        models: 1,
    })
}

/// Shattered ring `body` made a ring segment, with its city districts made the segment's and
/// its mining, generator and farming districts gone.
pub fn mended_ring(body: u32) -> Op {
    let change = |from: &str, to: Option<&str>| DistrictChange {
        from: from.to_owned(),
        to: to.map(|kind| ConvertedDistrict {
            kind: kind.to_owned(),
            ratio: 1.0,
        }),
    };
    ring_change(
        body,
        vec![
            change("district_city", Some("district_rw_city")),
            change("district_mining", None),
            change("district_generator", None),
            change("district_farming", None),
        ],
    )
}

/// Shattered ring `body` made a ring segment that has no place for a city.
pub fn cleared_ring(body: u32) -> Op {
    let city = DistrictChange {
        from: "district_city".to_owned(),
        to: None,
    };
    ring_change(body, vec![city])
}

fn ring_change(body: u32, districts: Vec<DistrictChange>) -> Op {
    let world = |class| built_world(class).expect("a built world");
    Op::SetBodyClass {
        body,
        from: world("pc_shattered_ring_habitable"),
        to: world("pc_ringworld_habitable"),
        districts,
        model: None,
    }
}

/// Habitat `body` made a Synaptic Lathe with model `model`.
pub fn modelled_lathe(body: u32, model: Option<&str>) -> Op {
    let world = |class| built_world(class).expect("a built world");
    Op::SetBodyClass {
        body,
        from: world("pc_habitat"),
        to: world("pc_cosmogenesis_world"),
        districts: Vec::new(),
        model: model.map(str::to_owned),
    }
}

/// The class changes of a built world, each on its sample.
pub fn built_world_changes() -> Vec<(&'static str, Session, Op)> {
    vec![
        ("districts converted", open_4_5(), mended_ring(2447)),
        ("districts removed", open_4_5(), cleared_ring(2447)),
        ("some of each", open(), mended_ring(177)),
        ("zone slots removed", open_4_6(), cleared_ring(4881)),
        (
            "model named",
            open_4_5(),
            modelled_lathe(6268, Some(LATHE_MODEL)),
        ),
    ]
}

pub(super) fn examples() -> Vec<Example> {
    vec![
        Example::save(Op::SetStarClass {
            system: 1,
            class: "sc_pulsar".to_owned(),
            bodies: vec![StarBody {
                body: 748,
                class: "pc_pulsar".to_owned(),
            }],
        }),
        Example::save(Op::SetBodySize {
            body: 748,
            size: 30,
        }),
        Example::save(Op::AddBodyModifier {
            body: 749,
            modifier: "terraforming_candidate".to_owned(),
            days: vec![-1],
            feature: None,
            flags: Vec::new(),
        }),
        Example::save_4_5(Op::RemoveBodyModifier {
            body: 151,
            modifier: "mineral_poor".to_owned(),
            feature: Some("pm_mineral_poor".to_owned()),
            flags: Vec::new(),
        }),
        Example::save_4_5(Op::AddAnomaly {
            body: 3,
            category: "asteroid_uninhabitable_category".to_owned(),
        }),
        Example::save_4_5(Op::RemoveAnomaly { body: 185 }),
        Example::save(Op::AddDeposit {
            body: 2,
            kind: "d_minerals_3".to_owned(),
        }),
        Example::save(Op::RemoveDeposit { deposit: 26 }),
        Example::save(Op::AddOrbitalLine {
            system: 217,
            orbit: 50.0,
            around: None,
        }),
        Example::save_4_6(Op::RemoveOrbitalLine {
            system: 349,
            line: 0,
        }),
        Example::save_4_5(Op::MoveBody {
            system: 1,
            body: 585,
            radius: 70.0,
            angle: 40.0,
        }),
        Example::save_4_5(Op::SetBodyParent {
            system: 1,
            body: 588,
            parent: Parent::Body(589),
            radius: 20.0,
            angle: 90.0,
        }),
        Example::save_4_5(Op::SetBodyRing {
            body: 585,
            ring: true,
        }),
        Example::save_4_5(Op::SetBodyModel {
            body: 585,
            entity: Some("ocean_paradise_planet_01_entity".to_owned()),
        }),
        Example::save(Op::SetBodyLandscape {
            body: 749,
            landscape: Some("pc_junkheap".to_owned()),
        }),
        Example::save_4_5(Op::SetBodyClass {
            body: 585,
            from: PlanetClassRule {
                class: "pc_barren".to_owned(),
                change: ClassChange::Uncolonised,
                models: 3,
            },
            to: PlanetClassRule {
                class: "pc_ocean".to_owned(),
                change: ClassChange::Any,
                models: 3,
            },
            districts: Vec::new(),
            model: None,
        }),
        Example::save_4_5(Op::AddBelt {
            system: 140,
            kind: "rocky_asteroid_belt".to_owned(),
            radius: 120.0,
        }),
        Example::save_4_5(Op::RemoveBelt {
            system: 140,
            index: 1,
        }),
        Example::save_4_5(Op::SetBeltRadius {
            system: 140,
            index: 0,
            radius: 55.0,
        }),
        Example::save_4_5(Op::SetBeltKind {
            system: 140,
            index: 0,
            kind: "icy_asteroid_belt".to_owned(),
        }),
        Example::save_4_5(Op::SetInnerRadius {
            system: 1,
            radius: 200.0,
        }),
        Example::save_4_5(Op::MoveBodyToSystem {
            body: 99,
            to: 216,
            at: None,
        }),
        Example::save_4_5(Op::RenameBody {
            body: 140,
            name: "Nova Terra".to_owned(),
        }),
        Example::save(Op::RemoveColony { body: 217 }),
        Example::save(Op::DeleteBody { body: 12 }),
        Example::save_4_5(meissa_v()),
        Example::save(Op::AddDigSite {
            body: 749,
            site_type: "site_lost_moments".to_owned(),
            difficulty: 1,
            days: None,
        }),
        Example::save(Op::RemoveDigSite { site: 0 }),
    ]
}
