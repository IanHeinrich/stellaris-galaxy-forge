//! Built worlds a colony settles: which of them a planet is offered, what each district becomes
//! on the change and what a colony loses, on hand-written classes and districts and on the real
//! install.

use sgf_core::entity::{ClassLoss, ColonyLoss, get_planet_page};
use sgf_core::ops::{ClassChange, DistrictChange, Op, PlanetClassRule};
use sgf_gamedata::GameData;

use crate::common;

const CLASSES: &str = "
pc_ring = { ringworld = yes colonizable = yes district_set = ring entity = ring_entity is_artificial_planet = yes }
pc_broken_ring = { ringworld = yes colonizable = yes district_set = broken entity = ring_entity is_artificial_planet = yes }
pc_square = { ringworld = yes colonizable = yes district_set = ring entity = square_entity is_artificial_planet = yes }
pc_hab = { habitat = yes colonizable = yes district_set = hab entity = hab_entity is_artificial_planet = yes }
pc_ring_section = { ringworld = yes colonizable = no entity = section_entity is_artificial_planet = yes }
pc_unnamed = { ringworld = yes colonizable = yes district_set = ring entity = ring_entity is_artificial_planet = yes }
pc_plain = { colonizable = yes district_set = standard entity = plain_entity }
";

/// Every class but `pc_unnamed`.
const NAMES: &str = "\u{feff}l_english:
 pc_ring: \"Ring\"
 pc_broken_ring: \"Broken Ring\"
 pc_square: \"Square\"
 pc_hab: \"Habitat\"
 pc_ring_section: \"Ring Section\"
 pc_plain: \"Plain\"
";

const DISTRICTS: &str = "
district_city = {
	potential = { OR = { uses_district_set = standard uses_district_set = broken } }
	convert_to = { district_hab_city district_ring_city }
}
district_farm = {
	potential = { exists = owner uses_district_set = broken }
	convert_to = { district_perk district_hab_city }
}
district_perk = {
	potential = { owner = { has_ascension_perk = ap_perk } }
}
district_ring_city = {
	potential = { exists = owner owner = { is_gestalt = no } uses_district_set = ring }
	convert_to = { district_city }
}
district_hab_city = {
	potential = { uses_district_set = hab }
}
";

fn structures() -> (tempfile::TempDir, GameData) {
    common::hand_written(&[
        ("common/planet_classes/00_classes.txt", CLASSES),
        ("common/districts/00_districts.txt", DISTRICTS),
        ("localisation/english/classes_l_english.yml", NAMES),
    ])
}

fn becomes(gd: &GameData, class: &str) -> Vec<String> {
    let def = gd.planet_classes.get(class).expect(class);
    gd.structure_shapes(def)
}

/// A built class a colony settles is a structure world; one no colony settles never changes.
/// Two are the same shape when they share a district set or a model, and no shared shape
/// chains: the square world shares the ring's set, the broken ring its model, and the square
/// and broken rings share neither.
#[test]
fn structure_worlds_are_grouped_by_district_set_or_model() {
    let (_dir, gd) = structures();
    assert!(matches!(
        gd.planet_class_rule("pc_ring").expect("ring").change,
        ClassChange::Structure(_)
    ));
    assert_eq!(
        gd.planet_class_rule("pc_ring_section")
            .expect("section")
            .change,
        ClassChange::Never
    );
    assert_eq!(becomes(&gd, "pc_ring"), ["pc_broken_ring", "pc_square"]);
    assert_eq!(becomes(&gd, "pc_broken_ring"), ["pc_ring"]);
    assert_eq!(becomes(&gd, "pc_square"), ["pc_ring"]);
    assert!(becomes(&gd, "pc_hab").is_empty());
    assert!(becomes(&gd, "pc_plain").is_empty());
}

/// A class with no name in the install is offered to no planet, but the op takes it, and a planet
/// that is one is offered the named classes of its shape.
#[test]
fn a_built_world_with_no_name_is_not_offered() {
    let (_dir, gd) = structures();
    assert!(!becomes(&gd, "pc_ring").contains(&"pc_unnamed".to_owned()));
    assert_eq!(
        becomes(&gd, "pc_unnamed"),
        ["pc_broken_ring", "pc_ring", "pc_square"]
    );
    let rule = |class| gd.planet_class_rule(class).expect(class).change;
    match (rule("pc_ring"), rule("pc_unnamed")) {
        (ClassChange::Structure(ring), ClassChange::Structure(unnamed)) => {
            assert!(ring.same_shape(&unnamed));
        }
        other => panic!("{other:?}"),
    }
}

/// Each district the old set may hold and the new one cannot takes the first `convert_to`
/// entry the new class may hold, judged by its district set alone; one with none goes. One that
/// asks for no district set counts as held by neither. A shared district set converts nothing.
#[test]
fn districts_convert_to_the_first_entry_the_new_class_may_hold() {
    let (_dir, gd) = structures();
    let change = |from: &str, to: Option<&str>| DistrictChange {
        from: from.to_owned(),
        to: to.map(str::to_owned),
    };
    assert_eq!(
        gd.district_changes("pc_broken_ring", "pc_ring"),
        [
            change("district_city", Some("district_ring_city")),
            change("district_farm", None),
        ]
    );
    assert_eq!(
        gd.district_changes("pc_ring", "pc_broken_ring"),
        [change("district_ring_city", Some("district_city"))]
    );
    assert!(gd.district_changes("pc_ring", "pc_square").is_empty());
}

/// The shell's class rules fill the district changes from the install, whatever the caller
/// sent, and only between structure worlds.
#[test]
fn class_rules_fill_the_district_changes() {
    let (_dir, gd) = structures();
    let op = |from: &str, to: &str| Op::SetBodyClass {
        body: 7,
        from: PlanetClassRule {
            class: from.to_owned(),
            change: ClassChange::Any,
            models: 0,
        },
        to: PlanetClassRule {
            class: to.to_owned(),
            change: ClassChange::Any,
            models: 0,
        },
        districts: vec![DistrictChange {
            from: "district_city".to_owned(),
            to: None,
        }],
    };
    let filled = |from, to| match GameData::with_class_rules(Some(&gd), op(from, to)) {
        Ok(Op::SetBodyClass { districts, .. }) => districts,
        other => panic!("{other:?}"),
    };
    assert_eq!(filled("pc_ring", "pc_broken_ring").len(), 1);
    assert!(filled("pc_ring", "pc_square").is_empty());
    assert!(filled("pc_plain", "pc_ring").is_empty());
}

/// The real install: the two rings share a shape and a habitat shares its with the Synaptic
/// Lathe. A segment keeps no district of a shattered ring but its city and nexus, and a
/// shattered ring none of a segment's. The Lathe keeps none of a habitat's.
#[test]
fn install_built_worlds_change_within_their_shape() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let ring = "pc_ringworld_habitable";
    let shattered = "pc_shattered_ring_habitable";
    let lathe = "pc_cosmogenesis_world";
    assert_eq!(becomes(gd, ring), [shattered]);
    assert_eq!(becomes(gd, shattered), [ring]);
    assert_eq!(becomes(gd, "pc_habitat"), [lathe]);
    assert_eq!(becomes(gd, lathe), ["pc_habitat"]);
    assert_eq!(becomes(gd, "pc_crystal_habitat"), [lathe, "pc_habitat"]);
    assert!(becomes(gd, "pc_ark").is_empty());

    let turned = |from: &str, to: &str| -> Vec<(String, Option<String>)> {
        let changes = gd.district_changes(from, to);
        changes.into_iter().map(|c| (c.from, c.to)).collect()
    };
    let mended = turned(shattered, ring);
    let of = |kind: &str| {
        let found = mended.iter().find(|(from, _)| from == kind);
        found.unwrap_or_else(|| panic!("{kind} fits")).1.as_deref()
    };
    assert_eq!(of("district_city"), Some("district_rw_city"));
    for kind in ["district_mining", "district_generator", "district_farming"] {
        assert_eq!(of(kind), None, "{kind}");
    }
    let broken = turned(ring, shattered);
    assert!(broken.iter().any(|(from, _)| from == "district_rw_city"));
    assert!(broken.iter().all(|(_, to)| to.is_none()), "{broken:?}");
    let habitat = turned("pc_habitat", lathe);
    assert!(
        habitat
            .iter()
            .any(|(from, _)| from == "district_hab_housing")
    );
    assert!(habitat.iter().all(|(_, to)| to.is_none()), "{habitat:?}");
    assert!(turned("pc_habitat", "pc_crystal_habitat").is_empty());
}

/// Hiffnar 177 of the 4.4 sample is a shattered ring whose mining, generator and farming
/// districts go when it is a segment. A planet that isn't a built world loses nothing.
#[test]
fn install_says_what_a_colony_loses_in_another_shape() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let session = common::open_4_4();
    let losses = |planet: u32| {
        let page = get_planet_page(session.doc(), planet).expect("a planet's page");
        gd.class_losses(session.doc(), &page).expect("what goes")
    };
    assert_eq!(
        losses(177),
        [ClassLoss {
            class: "pc_ringworld_habitable".to_owned(),
            lost: ColonyLoss {
                districts: 9,
                every_district: false,
                buildings: 0,
            },
        }]
    );
    assert!(losses(731).is_empty());
}
