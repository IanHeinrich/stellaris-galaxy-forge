//! The examples of the ops on stars, bodies, empires, belts and wormholes, and the batch.
use sgf_core::format::scenario::placed::{STAR_BODY, ambient_object_id, ruin_id};
use sgf_core::message::Message;
use sgf_core::ops::{
    ClassChange, EmpireFlag, EventTargetOf, FlagHolder, GalaxySetting, MapColorPair,
    MegastructurePlace, NebulaFootprint, NewBypass, NewMegastructure, NewName, NewPlanet, Op,
    Parent, PlanetClassRule, PreFtlRemains, SavedEntity, SavedTable, StarBody, SystemHeight,
};
use sgf_core::projections::galaxy::LGateOutcome;

use super::precursors::{add_vultaum, remove_vultaum};

use super::{
    ADDED_BODY, ADDED_EVENT_TARGET, ADDED_MEGASTRUCTURE, Example, PLACING_SYSTEM, chors_ring,
    chors_ring_removal, meissa_v, sol_habitat, sol_shipyard,
};

/// The ruin [`PLACING_SYSTEM`]'s `effect` block places.
fn placing_ruin() -> u32 {
    ruin_id(PLACING_SYSTEM, 0).expect("an id")
}

/// The ambient object [`PLACING_SYSTEM`]'s `effect` block places.
fn placing_ambient_object() -> u32 {
    ambient_object_id(PLACING_SYSTEM, 0).expect("an id")
}

/// The ring planet [`sol_shipyard`] spawns round its planet.
fn shipyard_ring() -> NewPlanet {
    let Op::AddMegastructure { spec, .. } = sol_shipyard() else {
        unreachable!("sol_shipyard adds a megastructure");
    };
    spec.planet.expect("a planet")
}

pub(super) fn examples() -> Vec<Example> {
    vec![
        Example::save(Op::SetLGateOutcome {
            outcome: LGateOutcome::LDrakes,
        }),
        Example::save(Op::SetGalaxySetting {
            setting: GalaxySetting::Difficulty("cadet".to_owned()),
        }),
        Example::save(Op::RestoreGalaxySetting {
            description: Message::new("ops.set_galaxy_setting")
                .arg("setting", Message::new("ops.galaxy_setting.crises"))
                .arg("value", "2"),
            key: "crises".to_owned(),
            text: Some("2.00".to_owned()),
        }),
        Example::save_4_5(Op::SetDate {
            date: "2301.03.25".parse().expect("a date"),
        }),
        Example::save(Op::SetStarClass {
            system: 1,
            class: "sc_pulsar".to_owned(),
            bodies: vec![StarBody {
                body: 748,
                class: "pc_pulsar".to_owned(),
                picture: None,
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
            found_by: None,
        }),
        Example::save_4_5(Op::RemoveAnomaly { body: 185 }),
        Example::save_4_5(Op::SetSurveyed {
            country: 0,
            body: 585,
            surveyed: true,
            marks: None,
        }),
        Example::save(Op::SetSurveyedBodies {
            country: 17,
            bodies: vec![749, 748],
            surveyed: false,
        }),
        Example::save_4_5(Op::AddVisitedSystem {
            country: 0,
            system: 12,
        }),
        Example::save_4_5(Op::AddVisitedSystems {
            country: 0,
            systems: vec![12, 11],
        }),
        // The last one visited, so that the inverse puts it back where it was.
        Example::save_4_5(Op::RemoveVisitedSystem {
            country: 0,
            system: 408,
        }),
        Example::save_4_5(Op::SetEmpireMapColors {
            country: 1,
            colors: Some(MapColorPair {
                border: "blue".to_owned(),
                fill: "dark_blue".to_owned(),
            }),
        }),
        Example::save_4_5(Op::SetEmpireFlag {
            country: 0,
            flag: EmpireFlag {
                icon_category: "blocky".to_owned(),
                icon_file: "flag_blocky_18.dds".to_owned(),
                background: "flag_BG_12.dds".to_owned(),
                primary: "blue".to_owned(),
                secondary: "dark_blue".to_owned(),
            },
        }),
        Example::save_4_5(Op::SetPreFtlAge {
            country: 36,
            age: "bronze_age".to_owned(),
            name: None,
            start: Default::default(),
        }),
        Example::save(Op::DeletePreFtl {
            country: 43,
            leave: PreFtlRemains::Planet,
        }),
        Example::save(Op::RenameEmpire {
            country: 0,
            name: "Sgf Dominion".to_owned(),
            value: None,
            custom_name: true,
        }),
        Example::save(Op::SetStoredResource {
            country: 0,
            resource: "energy".to_owned(),
            amount: 500.0,
            after: Vec::new(),
        }),
        Example::save(Op::SetLeaderLevel {
            leader: 687_865_873,
            level: 5,
            offer: vec!["leader_trait_resilient".to_owned()],
        }),
        Example::save(Op::SetLeaderAge {
            leader: 687_865_873,
            age: 50,
        }),
        Example::save(Op::RenameLeader {
            leader: 687_865_873,
            name: "Ada Lovelace".to_owned(),
        }),
        Example::save(Op::SetEmpireEthics {
            country: 0,
            ethics: crate::common::names(&["ethic_fanatic_pacifist", "ethic_xenophile"]),
        }),
        Example::save(Op::AddCivic {
            country: 0,
            civic: "civic_technocracy".to_owned(),
        }),
        Example::save(Op::RemoveCivic {
            country: 0,
            civic: "civic_idealistic_foundation".to_owned(),
            seat: None,
        }),
        Example::save(Op::AddLeaderTrait {
            leader: 687_865_873,
            r#trait: "leader_trait_resilient".to_owned(),
            replaces: Vec::new(),
        }),
        Example::save(Op::RemoveLeaderTrait {
            leader: 687_865_873,
            r#trait: "leader_trait_roamer".to_owned(),
        }),
        Example::save(Op::AddSpeciesTrait {
            species: 2_868_903_937,
            r#trait: "trait_intelligent".to_owned(),
        }),
        Example::save(Op::RemoveSpeciesTrait {
            species: 2_868_903_937,
            r#trait: "trait_nomadic".to_owned(),
        }),
        Example::save(Op::RecruitLeader { leader: 16_777_268 }),
        Example::save(Op::AddLeader {
            country: 0,
            leader: Box::new(crate::common::new_leader(2_868_903_937)),
        }),
        Example::save(Op::AddParagon {
            country: 0,
            paragon: Box::new(crate::common::jariden()),
        }),
        Example::save(Op::AddGray { country: 0 }),
        Example::save(Op::RemoveLeader {
            leader: 687_865_873,
        }),
        Example::save(Op::SetLeaderEmpire {
            leader: 687_865_873,
            country: 1,
        }),
        Example::save(Op::AddSystemFromSpec {
            spec: crate::common::spec::dorellion(),
        }),
        Example::save(Op::AddDeposit {
            body: 2,
            kind: "d_minerals_3".to_owned(),
        }),
        Example::save(Op::RemoveDeposit { deposit: 26 }),
        Example::save(Op::AddOrbitalLine {
            system: 217,
            orbit: 50.0,
            around: None,
            line: None,
            coordinate: None,
        }),
        Example::save_4_6(Op::RemoveOrbitalLine {
            system: 349,
            line: 0,
        }),
        Example::added(Op::ReplaceSystemFromSpec {
            system: 791,
            spec: crate::common::spec::rerolled(crate::common::spec::dorellion()),
        }),
        Example::save(Op::SetNebulaTurbulent {
            nebula: 0,
            turbulent: true,
        }),
        Example::save(Op::SetNebulaFootprints {
            footprints: vec![NebulaFootprint {
                system: 108,
                cloud: None,
                cloaking: false,
                turbulent: false,
            }],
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
            look: None,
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
        Example::save_4_6(Op::MoveFleet {
            fleet: 170,
            system: 56,
            at: (40.0, 0.0),
            body: None,
        }),
        Example::save_4_6(Op::DeleteFleet { fleet: 170 }),
        Example::save_4_5(Op::RenameBody {
            body: 140,
            name: NewName::Literal("Nova Terra".to_owned()),
        }),
        Example::save(Op::RemoveColony { body: 217 }),
        Example::save(Op::DeleteBody { body: 12 }),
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
        Example::save_4_5(Op::RestoreEntities {
            description: sgf_core::message::Message::new("ops.restored")
                .arg("what", "construction queue 0"),
            entities: vec![SavedEntity {
                table: SavedTable::ConstructionQueue,
                id: 0,
                text: "0=
			{
				owner=4294967295
				location=
				{
					type=2
					id=2
				}
				simultaneous=1
				type=planet
			}"
                .to_owned(),
            }],
        })
        .and_scenario(Op::RestoreEntities {
            description: sgf_core::message::Message::new("ops.removed_modifier")
                .arg("modifier", "pulsar_radiation")
                .arg("body", "system #11"),
            entities: vec![SavedEntity {
                table: SavedTable::System,
                id: PLACING_SYSTEM,
                text: concat!(
                    "system = { id = \"11\" position = { x = -150 y = -30 } effect = { ",
                    "spawn_megastructure = { type = \"gateway_ruined\" orbit_distance = 60 ",
                    "orbit_angle = 90 random_pos = no } ",
                    "create_ambient_object = { type = \"derelict_ship_object\" location = this } ",
                    "last_created_ambient_object = { set_location = { target = prev distance = 30 ",
                    "angle = 0 } } } }",
                )
                .to_owned(),
            }],
        }),
        Example::save_4_5(meissa_v()),
        Example::added_body(Op::RemoveBody { body: ADDED_BODY }),
        Example::save_4_5(sol_habitat()),
        Example::save_4_5(Op::AddSpawnedPlanet {
            body: 4,
            planet: shipyard_ring(),
        }),
        Example::save_4_5(chors_ring(Some(0))),
        Example::added_ring_world(chors_ring_removal()),
        Example::save(Op::AddDigSite {
            body: 749,
            site_type: "site_lost_moments".to_owned(),
            difficulty: 1,
        }),
        Example::save(Op::RemoveDigSite { site: 0 }),
        Example::save(Op::AddEventTarget {
            name: "sgf_other_target".to_owned(),
            target: EventTargetOf::Body { body: 749 },
        }),
        Example::added_event_target(Op::RemoveEventTarget {
            name: ADDED_EVENT_TARGET.to_owned(),
        }),
        Example::save(Op::AddFlag {
            holder: FlagHolder::Body { body: 749 },
            name: "sgf_example_flag".to_owned(),
            value: None,
        }),
        Example::save(Op::RemoveFlag {
            holder: FlagHolder::Galaxy,
            name: "game_started".to_owned(),
        }),
        Example::save_4_6(add_vultaum()),
        Example::added_precursor(remove_vultaum()),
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
            construction: None,
            left_out: 0,
            body_flags: None,
        })
        .and_scenario(Op::RemoveMegastructure {
            megastructure: placing_ruin(),
            construction: None,
            left_out: 0,
            body_flags: None,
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
        Example::save(Op::SetSystemHeights {
            heights: vec![SystemHeight {
                system: 0,
                height: Some(10.0),
            }],
        }),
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
        Example::each(
            Op::Batch {
                description: sgf_core::message::Message::new("ops.moved")
                    .arg("what", "system 0 and cut its lane to 752"),
                ops: vec![
                    Op::MoveSystem {
                        system: 0,
                        x: -150.0,
                        y: 60.0,
                    },
                    Op::RemoveLane { a: 0, b: 752 },
                ],
            },
            Op::Batch {
                description: sgf_core::message::Message::new("ops.moved")
                    .arg("what", "system 0 and cut its lane to 5"),
                ops: vec![
                    Op::MoveSystem {
                        system: 0,
                        x: -150.0,
                        y: 60.0,
                    },
                    Op::RemoveLane { a: 0, b: 5 },
                ],
            },
        ),
    ]
}
