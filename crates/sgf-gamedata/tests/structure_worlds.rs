//! Built worlds a colony settles: which of them a planet is offered, what each district becomes
//! on the change and what a colony loses, on hand-written classes and districts and on the real
//! install.

use sgf_core::entity::{ClassLoss, ColonyLoss, get_planet_page};
use sgf_core::ops::{ClassChange, ConvertedDistrict, DistrictChange, Op, PlanetClassRule};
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
district_mine = {
	potential = { builds_broken = yes }
	convert_to = { district_hab_city }
}
district_perk = {
	potential = { owner = { has_ascension_perk = ap_perk } }
}
district_ring_city = {
	potential = { exists = owner owner = { is_gestalt = no } uses_district_set = ring }
	convert_to = { district_city }
	conversion_ratio = 0.5
}
district_hab_city = {
	potential = { uses_district_set = hab }
}
";

fn structures() -> (tempfile::TempDir, GameData) {
    common::hand_written(&[
        ("common/planet_classes/00_classes.txt", CLASSES),
        ("common/districts/00_districts.txt", DISTRICTS),
        (
            "common/scripted_triggers/00_triggers.txt",
            "builds_broken = { uses_district_set = broken }",
        ),
        ("localisation/english/classes_l_english.yml", NAMES),
    ])
}

fn becomes(gd: &GameData, class: &str) -> Vec<String> {
    let def = gd.bodies.planet_classes.get(class).expect(class);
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

/// A district set that ordinary planets build from too, whatever its name, says nothing of a
/// built world's shape, so two that share it are offered to each other only when they share a
/// model.
#[test]
fn a_district_set_of_ordinary_planets_is_no_shape() {
    let classes = "
pc_plain = { colonizable = yes district_set = standard entity = plain_entity }
pc_hive = { colonizable = yes district_set = hive entity = plain_entity }
pc_flat = { colonizable = yes district_set = standard entity = flat_entity is_artificial_planet = yes }
pc_birch = { colonizable = yes district_set = standard entity = birch_entity is_artificial_planet = yes }
pc_flat_frozen = { colonizable = yes district_set = standard entity = flat_entity is_artificial_planet = yes }
pc_hive_ship = { colonizable = yes district_set = hive entity = ship_entity is_artificial_planet = yes }
pc_hive_moon = { colonizable = yes district_set = hive entity = moon_entity is_artificial_planet = yes }
";
    let keys = classes.lines().filter_map(|line| line.split_once(" = "));
    let names: String = keys
        .map(|(key, _)| format!(" {key}: \"{key} named\"\n"))
        .collect();
    let (_dir, gd) = common::hand_written(&[
        ("common/planet_classes/00_classes.txt", classes),
        (
            "localisation/english/classes_l_english.yml",
            &format!("\u{feff}l_english:\n{names}"),
        ),
    ]);
    assert_eq!(becomes(&gd, "pc_flat"), ["pc_flat_frozen"]);
    assert!(becomes(&gd, "pc_birch").is_empty());
    assert!(becomes(&gd, "pc_hive_ship").is_empty());
    let rule = |class| gd.planet_class_rule(class).expect(class).change;
    match (rule("pc_flat"), rule("pc_birch")) {
        (ClassChange::Structure(flat), ClassChange::Structure(birch)) => {
            assert!(!flat.same_shape(&birch));
        }
        other => panic!("{other:?}"),
    }
}

/// Each district the old set may hold and the new one cannot takes the first `convert_to`
/// entry the new class may hold, judged by its district set alone, at its own
/// `conversion_ratio`; one with none goes. One that asks for no district set, itself or through a
/// scripted trigger, counts as held by neither. A shared district set converts nothing.
#[test]
fn districts_convert_to_the_first_entry_the_new_class_may_hold() {
    let (_dir, gd) = structures();
    let change = |from: &str, to: Option<(&str, f64)>| DistrictChange {
        from: from.to_owned(),
        to: to.map(|(kind, ratio)| ConvertedDistrict {
            kind: kind.to_owned(),
            ratio,
        }),
    };
    assert_eq!(
        gd.district_changes("pc_broken_ring", "pc_ring"),
        [
            change("district_city", Some(("district_ring_city", 1.0))),
            change("district_farm", None),
            change("district_mine", None),
        ]
    );
    assert_eq!(
        gd.district_changes("pc_ring", "pc_broken_ring"),
        [change("district_ring_city", Some(("district_city", 0.5)))]
    );
    assert!(gd.district_changes("pc_ring", "pc_square").is_empty());
}

/// A completed class change takes the rules of both classes from the install, whatever the caller
/// sent, and its district changes and model only where the caller gave none.
#[test]
fn a_class_change_keeps_the_districts_and_model_it_is_given() {
    let (_dir, gd) = structures();
    let sent = |class: &str| PlanetClassRule {
        class: class.to_owned(),
        change: ClassChange::Any,
        models: 9,
    };
    let own = vec![DistrictChange {
        from: "district_own".to_owned(),
        to: None,
    }];
    let session = common::open_4_5();
    let filled = |from: &str, to: &str, given: &[DistrictChange], model: Option<&str>| {
        let op = Op::SetBodyClass {
            body: 7,
            from: sent(from),
            to: sent(to),
            districts: given.to_vec(),
            model: model.map(str::to_owned),
        };
        match GameData::complete(Some(&gd), &session, op) {
            Ok(Op::SetBodyClass {
                from: old,
                to: new,
                districts,
                model,
                ..
            }) => {
                assert_eq!(Some(old), gd.planet_class_rule(from));
                assert_eq!(Some(new), gd.planet_class_rule(to));
                (districts, model)
            }
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(
        filled("pc_ring", "pc_broken_ring", &[], None),
        (gd.district_changes("pc_ring", "pc_broken_ring"), None)
    );
    assert!(filled("pc_ring", "pc_square", &[], None).0.is_empty());
    assert!(filled("pc_plain", "pc_ring", &[], None).0.is_empty());
    assert_eq!(
        filled("pc_ring", "pc_broken_ring", &own, Some("own_entity")),
        (own.clone(), Some("own_entity".to_owned()))
    );
}

/// Planets of the 4.5 sample: a colony of country 0, which builds in `mammalian_01`, a colony of
/// country 1, in `humanoid_01`, a planet with no colony in country 0's Alari, and one in Xu Nur,
/// which nobody owns.
const MAMMALIAN: u32 = 2;
const HUMANOID: u32 = 18;
const IN_ALARI: u32 = 6;
const IN_XU_NUR: u32 = 585;
/// A colony of a pre-FTL civilisation with no culture of its own, in a system country 16777220
/// owns, which builds in `molluscoid_01`.
const OF_PRE_FTL: u32 = 58;
/// A colony of country 16777226, in `fallen_empire_01`, which the game has no habitat of.
const OF_FALLEN_EMPIRE: u32 = 385;

/// The model the op that makes planet `body` of the 4.5 sample a `to` is given.
fn given(gd: &GameData, body: u32, from: &str, to: &str) -> Option<String> {
    let rule = |class: &str| PlanetClassRule {
        class: class.to_owned(),
        change: ClassChange::Never,
        models: 0,
    };
    let op = Op::SetBodyClass {
        body,
        from: rule(from),
        to: rule(to),
        districts: Vec::new(),
        model: None,
    };
    match GameData::complete(Some(gd), &common::open_4_5(), op) {
        Ok(Op::SetBodyClass { model, .. }) => model,
        other => panic!("{other:?}"),
    }
}

/// A structure type `key` whose completion leaves `what` in the system.
fn structure(key: &str, what: &str) -> String {
    format!(
        "{key} = {{ on_build_complete = {{ solar_system = {{ {what} }} remove_megastructure = fromfrom }} }}\n"
    )
}

/// A planet of class `class` spawned beside the body its structure stands at, with model `model`.
fn beside(class: &str, model: &str) -> String {
    format!(
        "spawn_planet = {{ class = {class} location = fromfrom.planet orbit_location = yes \
         orbit_distance_offset = 5 size = 3 init_effect = {{ set_planet_entity = {{ {model} }} }} }}"
    )
}

/// A built world takes the model its own megastructure names as it spawns it, an owner's culture
/// before the name where the spawn puts one there: the planet's owner's, or its system's for a
/// planet with none. A class that is spawned with several models takes that of the first type by
/// key. One no structure spawns by itself beside a body, as a ring's segment, takes none, and so
/// does one whose model the install doesn't define, or not in that culture.
#[test]
fn a_built_world_takes_the_model_its_megastructure_gives_it() {
    let spawns = [
        structure(
            "fx_lathe",
            &beside("pc_lathe", "entity = lathe_phase_1_entity"),
        ),
        structure(
            "fx_hab_1",
            &beside(
                "pc_hab",
                "entity = hab_phase_entity graphical_culture = from",
            ),
        ),
        structure("fx_hab_2", &beside("pc_hab", "entity = other_entity")),
        structure(
            "fx_square",
            &beside("pc_square", "entity = undefined_entity"),
        ),
        structure(
            "fx_ring",
            "spawn_megastructure = { type = fx_part orbit_angle = 0 orbit_distance = 45 \
             init_effect = { save_event_target_as = fx_at } } \
             spawn_planet = { class = pc_ring location = event_target:fx_at size = 3 \
             init_effect = { set_planet_entity = { entity = lathe_phase_1_entity } } }",
        ),
        "fx_part = { }\n".to_owned(),
        structure(
            "fx_plain",
            &beside("pc_plain", "entity = lathe_phase_1_entity"),
        ),
    ];
    let classes = format!(
        "{CLASSES}pc_lathe = {{ cosmogenesis_world = yes colonizable = yes district_set = lathe entity = hab_entity is_artificial_planet = yes }}\n"
    );
    let assets: String = [
        "lathe_phase_1_entity",
        "other_entity",
        "mammalian_01_hab_phase_entity",
        "molluscoid_01_hab_phase_entity",
    ]
    .map(|name| format!("entity = {{ name = \"{name}\" }}\n"))
    .concat();
    let (_dir, gd) = common::hand_written(&[
        ("common/planet_classes/00_classes.txt", &classes),
        ("common/megastructures/00_spawns.txt", &spawns.concat()),
        ("gfx/models/00_built.asset", &assets),
    ]);
    let lathe = Some("lathe_phase_1_entity".to_owned());
    let habitat = Some("mammalian_01_hab_phase_entity".to_owned());
    for body in [MAMMALIAN, HUMANOID, IN_ALARI, IN_XU_NUR] {
        assert_eq!(given(&gd, body, "pc_hab", "pc_lathe"), lathe, "{body}");
    }
    assert_eq!(given(&gd, MAMMALIAN, "pc_lathe", "pc_hab"), habitat);
    assert_eq!(given(&gd, IN_ALARI, "pc_lathe", "pc_hab"), habitat);
    assert_eq!(given(&gd, HUMANOID, "pc_lathe", "pc_hab"), None);
    assert_eq!(given(&gd, OF_PRE_FTL, "pc_lathe", "pc_hab"), None);
    assert_eq!(given(&gd, IN_XU_NUR, "pc_lathe", "pc_hab"), None);
    for class in ["pc_square", "pc_ring", "pc_broken_ring", "pc_plain"] {
        assert_eq!(given(&gd, MAMMALIAN, "pc_plain", class), None, "{class}");
    }
}

/// The real install: a Synaptic Lathe takes the first of its three models, whoever owns it, and a
/// habitat its owner's, as the one the editor adds has. The rings and the built worlds no
/// megastructure spawns take none.
#[test]
fn install_names_the_model_of_a_lathe_and_a_habitat() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let (habitat, lathe) = ("pc_habitat", "pc_cosmogenesis_world");
    let (ring, shattered) = ("pc_ringworld_habitable", "pc_shattered_ring_habitable");
    let phase_1 = Some("neural_calculator_phase_1_entity".to_owned());
    let cultured = |culture| Some(format!("{culture}_habitat_phase_03_entity"));
    for from in [habitat, "pc_crystal_habitat", "pc_warden_guardian"] {
        assert_eq!(given(gd, MAMMALIAN, from, lathe), phase_1, "{from}");
        assert_eq!(given(gd, IN_XU_NUR, from, lathe), phase_1, "{from}");
    }
    assert_eq!(
        given(gd, MAMMALIAN, lathe, habitat),
        cultured("mammalian_01")
    );
    assert_eq!(given(gd, HUMANOID, lathe, habitat), cultured("humanoid_01"));
    assert_eq!(
        given(gd, IN_ALARI, lathe, habitat),
        cultured("mammalian_01")
    );
    assert_eq!(given(gd, IN_XU_NUR, lathe, habitat), None);
    assert_eq!(given(gd, OF_FALLEN_EMPIRE, lathe, habitat), None);
    for (from, to) in [
        (ring, shattered),
        (shattered, ring),
        (habitat, "pc_crystal_habitat"),
        ("pc_barren", "pc_ocean"),
    ] {
        assert_eq!(given(gd, MAMMALIAN, from, to), None, "{to}");
    }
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
        (changes.into_iter())
            .map(|c| (c.from, c.to.map(|to| to.kind)))
            .collect()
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

fn body_model(gd: &GameData, class: &str) -> Option<String> {
    let views = gd.planet_class_views();
    common::by_key(&views, class).body_model.clone()
}

/// A habitat and a ring world are drawn from their model, and so is a class with a mark of its
/// own that is drawn with one of theirs, unless that model draws nothing. A class with any other
/// model is not.
#[test]
fn a_class_is_drawn_from_the_model_it_shares_with_a_habitat_or_a_ring_world() {
    let (_dir, gd) = common::hand_written(&[
        (
            "gfx/models/00_site.asset",
            "entity = { name = \"site_entity_01_entity\" }\n",
        ),
        (
            "common/planet_classes/00_classes.txt",
            "
pc_hab = { habitat = yes entity = hab_entity }
pc_lathe = { cosmogenesis_world = yes is_artificial_planet = yes entity = hab_entity }
pc_ark = { is_artificial_planet = yes entity = ark_entity }
pc_plain = { colonizable = yes district_set = standard entity = plain_entity }
pc_bare = { habitat = yes }
pc_bare_too = { is_artificial_planet = yes }
pc_hidden_hab = { habitat = yes entity = site_entity }
pc_site = { is_artificial_planet = yes entity = site_entity }
pc_spire = { habitat = yes entity = city_entity }
pc_city = { colonizable = yes district_set = city entity = city_entity }
",
        ),
    ]);
    let model = Some("hab_entity_01_entity");
    assert_eq!(body_model(&gd, "pc_hab").as_deref(), model);
    assert_eq!(body_model(&gd, "pc_lathe").as_deref(), model);
    let hidden = body_model(&gd, "pc_hidden_hab");
    assert_eq!(hidden.as_deref(), Some("site_entity_01_entity"));
    for class in [
        "pc_ark",
        "pc_plain",
        "pc_bare",
        "pc_bare_too",
        "pc_site",
        "pc_city",
    ] {
        assert_eq!(body_model(&gd, class), None, "{class}");
    }
}

/// The Synaptic Lathe is drawn as the habitat it shares a model with, one the game built as the
/// model its save names, and each of them bakes. It keeps its flat icon elsewhere.
#[test]
fn install_draws_a_synaptic_lathe_from_its_model() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let views = gd.planet_class_views();
    let lathe = common::by_key(&views, "pc_cosmogenesis_world");
    let habitat = common::by_key(&views, "pc_habitat");
    let model = lathe.body_model.as_deref().expect("a model");
    assert_eq!(model, "orbital_habitat_01_entity");
    assert_eq!(lathe.body_model, habitat.body_model);
    assert_eq!(lathe.flat_art, Some(true));
    assert_eq!(lathe.disc_scale, None);
    let (_cache, textures) = common::temp_textures();
    for entity in [
        model,
        "neural_calculator_phase_1_entity",
        "neural_calculator_phase_2_entity",
        "neural_calculator_phase_3_entity",
    ] {
        for culture in ["mammalian_01", "none"] {
            let sprite = gd.texture(&textures, &format!("model:{culture}:{entity}"));
            assert!(
                sprite.model.is_some(),
                "{culture} {entity}: {:?}",
                sprite.error
            );
        }
    }
}
