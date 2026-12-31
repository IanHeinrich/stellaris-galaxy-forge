//! Which megastructure each type belongs to, the row it stands in and how far built it is, on
//! the installed game and on the player's own mods.

use std::collections::BTreeMap;

use sgf_gamedata::GameData;
use sgf_gamedata::registries::megastructure_rows::{Progress, RowKind, Variant};

use crate::common;

/// The rows of the megastructure `key` belongs to, in order.
fn rows(gd: &GameData, key: &str) -> Vec<(RowKind, Vec<String>)> {
    let types = &gd.structures.megastructures;
    let family = &types.get(key).expect(key).row.as_ref().expect(key).family;
    let mut rows: BTreeMap<u32, (RowKind, BTreeMap<u32, String>)> = BTreeMap::new();
    for def in types.iter() {
        if let Some(row) = def.row.as_ref().filter(|row| row.family == *family) {
            let (_, stages) = rows.entry(row.row).or_insert((row.kind, BTreeMap::new()));
            stages.insert(row.stage, def.key.clone());
        }
    }
    rows.into_values()
        .map(|(kind, stages)| (kind, stages.into_values().collect()))
        .collect()
}

fn row<const N: usize>(kind: RowKind, keys: [&str; N]) -> (RowKind, Vec<String>) {
    (kind, keys.map(str::to_owned).to_vec())
}

#[test]
fn each_megastructures_stages_branches_and_ruins_have_rows_of_their_own() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let nexus = [
        row(
            RowKind::Build,
            [
                "think_tank_0",
                "think_tank_1",
                "think_tank_2",
                "think_tank_3",
            ],
        ),
        row(RowKind::Variant, ["think_tank_4"]),
        row(RowKind::Ruins, ["think_tank_ruined", "think_tank_restored"]),
        row(RowKind::Ruins, ["think_tank_permanently_ruined"]),
    ];
    assert_eq!(rows(gd, "think_tank_ruined"), nexus);
    let catapult = [
        row(
            RowKind::Build,
            [
                "quantum_catapult_0",
                "quantum_catapult_1",
                "quantum_catapult_2",
                "quantum_catapult_3",
            ],
        ),
        row(RowKind::Variant, ["quantum_catapult_improved_slingshot"]),
        row(
            RowKind::Ruins,
            ["quantum_catapult_ruined", "quantum_catapult_restored"],
        ),
        row(RowKind::Ruins, ["quantum_catapult_permanently_ruined"]),
        row(
            RowKind::Ruins,
            [
                "quantum_catapult_ruined_slingshot",
                "quantum_catapult_restored_slingshot",
            ],
        ),
    ];
    assert_eq!(rows(gd, "quantum_catapult_0"), catapult);
    let swarm = [row(
        RowKind::Build,
        ["dyson_swarm_1", "dyson_swarm_2", "dyson_swarm_3"],
    )];
    assert_eq!(rows(gd, "dyson_swarm_1"), swarm);
    let gateways = [
        row(RowKind::Build, ["gateway_0", "gateway_final"]),
        row(RowKind::Ruins, ["gateway_derelict"]),
        row(RowKind::Ruins, ["gateway_ruined", "gateway_restored"]),
    ];
    assert_eq!(rows(gd, "gateway_final"), gateways);
    let ness = [row(
        RowKind::Build,
        ["gateway_ness_ruined", "gateway_ness_restored"],
    )];
    assert_eq!(rows(gd, "gateway_ness_restored"), ness);
}

#[test]
fn a_type_says_how_far_built_it_is_and_which_ruin() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let state = |key: &str| {
        let def = gd.structures.megastructures.get(key).expect(key);
        (def.variant, def.progress)
    };
    let stage = |stage| (None, Progress::Stage { stage });
    assert_eq!(state("dyson_sphere_0"), (None, Progress::Site));
    assert_eq!(state("dyson_sphere_4"), stage(4));
    // An event builds a disco over the finished sphere.
    assert_eq!(state("dyson_sphere_5"), (None, Progress::Finished));
    // The first stage of a swarm works, so it is no site.
    assert_eq!(state("dyson_swarm_1"), stage(1));
    assert_eq!(state("dyson_swarm_2"), stage(2));
    assert_eq!(state("dyson_swarm_3"), (None, Progress::Finished));
    assert_eq!(state("hyper_relay"), (None, Progress::Finished));
    // The next stage is spawned in its place, so its row never outlives its construction.
    assert_eq!(state("ring_world_2_intermediate"), stage(1));
    assert_eq!(state("ring_world_3_intermediate"), stage(3));
    // Its completion leaves a starbase and removes the row from within the row's own scope.
    assert_eq!(state("deep_space_citadel_0"), (None, Progress::Site));
    let variant = |key| state(key).0;
    assert_eq!(variant("dyson_sphere_ruined"), Some(Variant::Ruined));
    assert_eq!(
        variant("dyson_sphere_permanently_ruined"),
        Some(Variant::PermanentlyRuined)
    );
    assert_eq!(variant("dyson_gun_0_restored"), Some(Variant::Restored));
    assert_eq!(variant("gateway_derelict"), Some(Variant::Derelict));
    assert_eq!(variant("gateway_final"), None);
}

#[test]
fn a_mods_type_the_game_builds_on_from_is_not_finished() {
    let Some(gd) = common::giga() else {
        return;
    };
    let progress = |key: &str| gd.structures.megastructures.get(key).expect(key).progress;
    assert_eq!(progress("alderson_disk_1"), Progress::Stage { stage: 1 });
    assert_eq!(progress("asteroid_manufactory_0"), Progress::Site);
    assert_eq!(progress("hyper_relay"), Progress::Finished);
    assert_eq!(progress("dyson_sphere_5"), Progress::Finished);
}

/// Gigas builds a Dyson Sphere per star class by a swap of the one the player builds.
#[test]
fn a_type_only_a_star_class_swap_makes_has_no_row() {
    let Some(gd) = common::giga() else {
        return;
    };
    let placed = |key: &str| {
        gd.structures
            .megastructures
            .get(key)
            .expect(key)
            .row
            .is_some()
    };
    assert!(placed("star_lifter_0"));
    assert!(!placed("star_lifter_0_o_star"));
    let matrioshka = [row(
        RowKind::Build,
        [
            "matrioshka_brain_0_g_star",
            "matrioshka_brain_1_g_star",
            "matrioshka_brain_2_g_star",
            "matrioshka_brain_3_g_star",
            "matrioshka_brain_4_g_star",
            "matrioshka_brain_5_g_star",
        ],
    )];
    assert_eq!(rows(gd, "matrioshka_brain_0_g_star"), matrioshka);
}
