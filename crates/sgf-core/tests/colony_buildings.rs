//! The districts, zones and buildings on a colony's page, copied from each sample save's own
//! text. 4.6 names a district's zones through `zone_slots`, 4.4 and 4.5 name them directly.

use sgf_core::document::Document;
use sgf_core::entity::get_planet_page;

use crate::common;

#[track_caller]
fn check(
    doc: &Document,
    planet: u32,
    name: &str,
    districts: &[(&str, u32)],
    zones: &[&str],
    buildings: &[&str],
) {
    let page = get_planet_page(doc, planet).unwrap_or_else(|e| panic!("planet {planet}: {e}"));
    assert!(
        format!("{:?}", page.name).contains(name),
        "planet {planet} is {:?}",
        page.name
    );
    let colony = page.colony.expect("a colony");
    let built: Vec<(&str, u32)> = colony
        .districts
        .iter()
        .map(|d| (d.kind.as_str(), d.level))
        .collect();
    assert_eq!(built, districts, "{name}'s districts");
    assert_eq!(colony.zones, zones, "{name}'s zones");
    assert_eq!(colony.buildings, buildings, "{name}'s buildings");
}

#[test]
fn a_4_6_empires_capital_lists_the_zones_its_slots_hold() {
    check(
        &common::load_4_6(),
        3,
        "SPEC_Korinth_planet",
        &[
            ("district_city", 4),
            ("district_geothermal", 2),
            ("district_melting", 2),
        ],
        &["zone_default", "zone_research_unity", "zone_industrial"],
        &[
            "building_capital",
            "building_stronghold",
            "building_precinct_house",
            "building_hydroponics_farm",
            "building_astrometeorology_observation_center",
            "building_temple",
            "building_factory_1",
        ],
    );
}

#[test]
fn a_4_6_fallen_empires_world_lists_the_zones_of_every_district() {
    check(
        &common::load_4_6(),
        71,
        "NAME_The_Core",
        &[
            ("district_city", 20),
            ("district_generator", 2),
            ("district_mining", 2),
            ("district_farming", 1),
        ],
        &[
            "zone_default",
            "zone_foundry",
            "zone_fortress",
            "zone_energy",
            "zone_minerals",
            "zone_food",
        ],
        &[
            "building_ancient_palace",
            "building_affluence_center",
            "building_fe_security_2",
            "building_nano_forge",
            "building_dimensional_fabricator",
            "building_dimensional_fabricator",
            "building_planetary_shield_generator",
            "building_fe_stronghold",
            "building_class_4_singularity",
            "building_energy_nexus",
            "building_fe_mine_2",
            "building_mineral_purification_hub",
            "building_nourishment_center",
            "building_food_processing_center",
        ],
    );
}

/// Two of the district's three slots hold no zone.
#[test]
fn a_4_6_pre_ftl_world_skips_its_empty_slots() {
    check(
        &common::load_4_6(),
        1170,
        "Kuhlehm",
        &[("district_city", 1)],
        &["zone_default"],
        &[
            "building_stone_palace",
            "building_urban_dwellings",
            "building_primitive_factory",
            "building_primitive_mine",
        ],
    );
}

#[test]
fn a_4_5_capital_lists_the_zones_its_districts_name() {
    check(
        &common::load_4_5(),
        18,
        "SPEC_Nagyari_planet",
        &[
            ("district_city", 3),
            ("district_generator", 3),
            ("district_mining", 2),
            ("district_farming", 4),
        ],
        &["zone_default", "zone_research_unity", "zone_industrial"],
        &[
            "building_capital",
            "building_medical_1",
            "building_research_lab_1",
            "building_galactic_memorial_1",
            "building_factory_1",
        ],
    );
}

#[test]
fn a_4_4_capital_lists_the_zones_its_districts_name() {
    check(
        &common::load(),
        3,
        "NAME_Earth",
        &[
            ("district_city", 3),
            ("district_generator", 3),
            ("district_mining", 2),
            ("district_farming", 4),
        ],
        &["zone_default", "zone_research_unity", "zone_industrial"],
        &[
            "building_capital",
            "building_holo_theatres",
            "building_commercial_zone",
            "building_factory_1",
        ],
    );
}

/// Counted from the save's text. Its 22nd colony is an arkship's, which is on no planet.
#[test]
fn every_4_6_colony_page_together_lists_every_zone_and_building() {
    let session = common::open_4_6();
    let mut colonies = 0;
    let mut districts = 0;
    let mut zones = 0;
    let mut buildings = 0;
    for &system in session.graph().systems.keys() {
        for planet in common::planets(&session, system) {
            let page = get_planet_page(session.doc(), planet.id).expect("a planet page");
            let Some(colony) = page.colony else {
                continue;
            };
            colonies += 1;
            // No colony in this save has two districts of one type, which the page would sum.
            districts += colony.districts.len();
            zones += colony.zones.len();
            buildings += colony.buildings.len();
        }
    }
    assert_eq!((colonies, districts, zones, buildings), (21, 59, 83, 201));
}
