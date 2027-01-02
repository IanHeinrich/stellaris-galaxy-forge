//! Visual definition registries on the synthetic fixture install, then
//! against the real Stellaris install when this machine has one.

use crate::common;

use sgf_core::format::save::details::DetailsResolver;
use sgf_core::views::details::{ClassPool, SpawnClass};
use sgf_gamedata::Diagnostic;
use sgf_gamedata::registries::ship_sizes::ShipRole;
use sgf_gamedata::views::{MapColor, ShipSizeView, StarbaseLevelView, TerraformCandidateView};

#[test]
fn sprites_resolve() {
    let gd = common::cached_fixture();
    let sprites = &gd.drawing.sprites;
    assert_eq!(
        sprites.resolve("GFX_fixture_flat", None),
        Some(("gfx/interface/icons/fixture_flat.dds".to_owned(), None))
    );
    assert_eq!(
        sprites.resolve("GFX_fixture_camel", None),
        Some(("gfx/interface/icons/fixture_camel.dds".to_owned(), None))
    );
    assert_eq!(
        sprites.resolve("GFX_fixture_camel", Some(2)),
        Some(("gfx/interface/icons/fixture_camel.dds".to_owned(), Some(2)))
    );
    assert_eq!(sprites.frame_count("GFX_fixture_sheet"), Some(6));
    assert_eq!(
        sprites.frame_count("GFX_fixture_sheet_frame"),
        Some(6),
        "a sheet-frame sprite reports its sheet's frame count"
    );
    assert_eq!(
        sprites.resolve("GFX_fixture_sheet_frame", None),
        Some(("gfx/interface/icons/fixture_sheet.dds".to_owned(), Some(4))),
        "the sheet's file, at the sprite's own default_frame"
    );
    assert_eq!(
        sprites.resolve("GFX_fixture_sheet_frame", Some(2)),
        Some(("gfx/interface/icons/fixture_sheet.dds".to_owned(), Some(2))),
        "an explicit frame overrides default_frame"
    );
    assert_eq!(sprites.resolve("GFX_unknown", None), None);
}

#[test]
fn a_mod_overrides_a_sprite_by_name() {
    let without_mods = common::cached_fixture();
    assert_eq!(
        without_mods
            .drawing
            .sprites
            .resolve("GFX_fixture_flat", None),
        Some(("gfx/interface/icons/fixture_flat.dds".to_owned(), None))
    );
    let with_mods = common::cached_fixture_with_mods();
    assert_eq!(
        with_mods.drawing.sprites.resolve("GFX_fixture_flat", None),
        Some((
            "gfx/interface/icons/fixture_flat_override.dds".to_owned(),
            None
        ))
    );
}

#[test]
fn colors_read_rgb_and_hsv() {
    let gd = common::cached_fixture();
    let colors = &gd.empires.colors;
    let navy = colors.entries.get("fixture_navy").expect("fixture_navy");
    assert_eq!(navy.flag, [10, 20, 30]);
    assert_eq!(navy.map, [40, 50, 60]);
    assert_eq!(navy.ship, [70, 80, 90]);

    let teal = colors.entries.get("fixture_teal").expect("fixture_teal");
    assert_eq!(teal.flag, [71, 179, 179]);
    assert_eq!(teal.map, [71, 179, 179]);
    assert_eq!(teal.ship, [71, 179, 179]);
}

/// The map paints territories in each swatch's `map` rgb, which differs from its `flag` rgb.
#[test]
fn the_install_gives_a_colour_a_map_rgb_of_its_own() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let orange = gd.empires.colors.entries.get("orange").expect("orange");
    assert_eq!(orange.flag, [215, 100, 35]);
    assert_eq!(orange.map, [237, 118, 25]);
}

/// The first `flag` (or any other duplicated colour key) wins, as `Def::scalar` reads every
/// other field of the same definition.
#[test]
fn a_duplicate_colour_key_reads_the_first_one() {
    let (_dir, gd) = common::hand_written(&[
        (
            "flags/colors.txt",
            "colors = {\n\tduped = { flag = rgb { 1 2 3 } flag = rgb { 9 9 9 } map = rgb { 0 0 0 } ship = rgb { 0 0 0 } }\n}\n",
        ),
        ("common/.keep", ""),
    ]);
    let duped = gd.empires.colors.entries.get("duped").expect("duped");
    assert_eq!(duped.flag, [1, 2, 3]);
}

#[test]
fn a_mod_shipping_its_own_colors_txt_supplies_the_palette_and_is_named_as_its_source() {
    let dir = tempfile::tempdir().expect("temp dir");
    let install = dir.path().join("install");
    let user_dir = dir.path().join("user");
    let flags = install.join("flags");
    std::fs::create_dir_all(install.join("common")).unwrap();
    std::fs::create_dir_all(install.join("localisation")).unwrap();
    std::fs::create_dir_all(&flags).unwrap();
    std::fs::write(
        flags.join("colors.txt"),
        "colors = {\n\tblue = { flag = rgb { 0 0 200 } map = rgb { 0 0 150 } ship = rgb { 0 0 100 } }\n}\n",
    )
    .unwrap();
    common::add_mod(
        &user_dir,
        "palette",
        &[(
            "flags/colors.txt",
            "colors = {\n\tmod_teal = { flag = rgb { 0 128 128 } map = rgb { 0 100 100 } ship = rgb { 0 80 80 } }\n}\n",
        )],
    );
    let load = |mods: &[&str]| {
        common::enable(&user_dir, mods);
        common::load_tree(&install, Some(&user_dir), true)
    };

    let vanilla = load(&[]);
    assert!(vanilla.empires.colors.entries.get("blue").is_some());
    assert_eq!(vanilla.empires.colors.source, None);

    let modded = load(&["palette"]);
    assert!(
        modded.empires.colors.entries.get("blue").is_none(),
        "the mod's file wins whole"
    );
    assert_eq!(
        modded.empires.colors.entries.get("mod_teal").map(|c| c.map),
        Some([0, 100, 100])
    );
    assert_eq!(modded.empires.colors.source.as_deref(), Some("palette"));
}

#[test]
fn deposit_produces_sums_repeated_keys_and_skips_triggers() {
    let gd = common::cached_fixture();
    let deposits = &gd.bodies.deposits;
    let glow = deposits.get("d_glow_2").expect("d_glow_2");
    assert_eq!(glow.produces, vec![("glow".to_owned(), 2.0)]);
    assert!(!glow.is_for_colonizable);

    let blocker = deposits
        .get("d_fixture_blocker")
        .expect("d_fixture_blocker");
    assert!(blocker.produces.is_empty());
    assert!(
        !blocker.is_for_colonizable,
        "absent is_for_colonizable reads as no, as the game's README says"
    );
    assert!(!blocker.orbital(), "no station works it");
    assert_eq!(blocker.category.as_deref(), Some("deposit_cat_blockers"));
}

#[test]
fn planet_class_colonizable_vs_star() {
    let gd = common::cached_fixture();
    let planet_classes = &gd.bodies.planet_classes;
    let meadow = planet_classes.get("pc_meadow").expect("pc_meadow");
    assert!(meadow.colonizable);
    assert!(!meadow.star);
    assert_eq!(meadow.climate.as_deref(), Some("wet"));

    let star = planet_classes
        .get("pc_fixture_star")
        .expect("pc_fixture_star");
    assert!(star.star);
    assert!(!star.colonizable);
}

#[test]
fn a_planet_list_is_no_planet_class_and_two_files_writing_lists_override_nothing() {
    let (_dir, gd) = common::hand_written(&[
        (
            "common/planet_classes/00_classes.txt",
            "pc_rock = {\n\tplanet_size = 10\n}\nrandom_list = {\n\tname = \"rl_one\"\n\tplanets = { pc_rock }\n}\n",
        ),
        (
            "common/planet_classes/01_more.txt",
            "pc_ice = {\n\tplanet_size = 10\n}\nrandom_list = {\n\tname = \"rl_two\"\n\tplanets = { pc_ice }\n}\n",
        ),
        ("localisation/english/fx_l_english.yml", "l_english:\n"),
    ]);
    let planet_classes = &gd.bodies.planet_classes;
    let classes: Vec<&str> = planet_classes.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(classes, ["pc_ice", "pc_rock"]);
    assert_eq!(gd.bodies.planet_lists.len(), 2);
    assert_eq!(common::reported(&gd), Vec::<&Diagnostic>::new());
}

#[test]
fn star_lists_are_read_in_both_forms_and_an_initializer_draws_from_them() {
    let (_dir, gd) = common::hand_written(&[
        (
            "common/star_classes/00_stars.txt",
            "sc_a = {
	class = a_star
	planet = { key = pc_a_star }
}
             sc_b = {
	class = b_star
	planet = { key = pc_b_star }
}
             random_list = {
	name = \"rl_one\"
	stars = { \"sc_b\" \"sc_a\" }
}
             rl_x = {
	stars = { sc_a }
}
",
        ),
        (
            "common/star_classes/01_more.txt",
            "random_list = {
	name = \"rl_two\"
	stars = { \"sc_a\" \"sc_b\" \"sc_a\" }
}
",
        ),
        (
            "common/planet_classes/00_planets.txt",
            "pc_a_star = {
	star = yes
}
pc_b_star = {
	star = yes
}
",
        ),
        (
            "common/solar_system_initializers/00_fx.txt",
            "fx_listed = {
	class = \"rl_two\"
             	planet = { class = star orbit_distance = 0 }
}
",
        ),
    ]);
    let star_lists = &gd.bodies.star_lists;
    let lists: Vec<(&str, Vec<&str>)> = star_lists
        .iter()
        .map(|l| (l.key.as_str(), l.stars.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        lists,
        [
            ("rl_one", vec!["sc_b", "sc_a"]),
            ("rl_two", vec!["sc_a", "sc_b", "sc_a"]),
            ("rl_x", vec!["sc_a"]),
        ],
        "both forms, each list by its own name, none under `random_list`"
    );
    let star_classes = &gd.bodies.star_classes;
    let classes: Vec<&str> = star_classes.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(classes, ["sc_a", "sc_b"], "a list is no star class");
    let details = gd
        .initializer_details(1, "fx_listed", None)
        .expect("fx_listed's details");
    let spawn = details.planets[0].spawn.as_ref().expect("a spawn");
    assert_eq!(
        spawn.class,
        SpawnClass::Rolled {
            pool: ClassPool::StarList {
                list: "rl_two".to_owned()
            }
        },
        "the star is drawn from the list, not stood in by the fallback"
    );
    assert_eq!(common::reported(&gd), Vec::<&Diagnostic>::new());
}

#[test]
fn starbase_level_frame_and_negative_frame() {
    let gd = common::cached_fixture();
    let starbase_levels = &gd.structures.starbase_levels;
    let hut = starbase_levels
        .get("starbase_level_hut")
        .expect("starbase_level_hut");
    assert_eq!(hut.icon_frame, Some(2));

    let roamer = starbase_levels
        .get("starbase_level_roamer")
        .expect("starbase_level_roamer");
    assert_eq!(roamer.icon_frame, None, "icon_frame = -1 means none");
    assert!(roamer.empire_shield);
    assert!(!hut.empire_shield);
}

/// The game names a starbase level by its ship size, whose key need not follow the level's:
/// `starbase_level_synth_queen_big` is built as `big_starbase_synth_queen`.
#[test]
fn a_starbase_level_names_the_ship_size_the_game_calls_it_by() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let name = |level: &str| {
        let view = StarbaseLevelView::from(gd.structures.starbase_levels.get(level).expect(level));
        gd.loc.name(&view.ship_size.expect("a ship size"))
    };
    for level in [
        "starbase_level_outpost",
        "starbase_level_synth_queen_big",
        "starbase_level_orbital_ring_tier_1",
        "starbase_level_civilian_arkship_1",
        "starbase_level_waystation_2",
    ] {
        assert!(name(level).is_some(), "{level} has no name");
    }
    assert_eq!(
        name("starbase_level_synth_queen_big").as_deref(),
        Some("Queen's Wall")
    );
}

#[test]
fn ship_size_icon_is_read_and_absent_icon_is_none() {
    let gd = common::cached_fixture();
    let ship_sizes = &gd.structures.ship_sizes;
    let hut = ship_sizes.get("starbase_hut").expect("starbase_hut");
    assert_eq!(hut.icon.as_deref(), Some("ship_size_military_1"));

    let roamer = ship_sizes.get("starbase_roamer").expect("starbase_roamer");
    assert_eq!(roamer.icon, None, "a ship size without an icon field");

    let view = ShipSizeView::from(hut);
    assert_eq!(view.key, "starbase_hut");
    assert_eq!(view.icon.as_deref(), Some("ship_size_military_1"));
}

#[test]
fn only_a_hull_that_stays_in_place_is_a_starbase() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let role = |key: &str| gd.structures.ship_sizes.get(key).expect(key).role;
    for key in [
        "starbase_outpost",
        "starbase_citadel",
        "starbase_waystation_3",
        "orbital_ring_tier_1",
        "starbase_deep_space_citadel_1",
    ] {
        assert_eq!(role(key), Some(ShipRole::Starbase), "{key}");
    }
    // The game gives these hulls a starbase's class too, and they fly.
    for key in ["juggernaut", "civilian_arkship_tier_1"] {
        assert_eq!(role(key), None, "{key}");
    }
    assert_eq!(role("crisis_corvette"), Some(ShipRole::Military));
}

#[test]
fn a_mod_overrides_a_ship_size_icon() {
    let without_mods = common::cached_fixture();
    assert_eq!(
        without_mods
            .structures
            .ship_sizes
            .get("science")
            .unwrap()
            .icon
            .as_deref(),
        Some("ship_size_science")
    );
    let with_mods = common::cached_fixture_with_mods();
    assert_eq!(
        with_mods
            .structures
            .ship_sizes
            .get("science")
            .unwrap()
            .icon
            .as_deref(),
        Some("ship_size_science_modded")
    );
}

#[test]
fn bypass_icon_frame_and_always_active_are_read_and_an_absent_frame_is_none() {
    let gd = common::cached_fixture();
    let bypasses = &gd.structures.bypasses;
    let gateway = bypasses.get("fixture_gateway").expect("fixture_gateway");
    assert_eq!(gateway.icon_frame, Some(25));

    let rift = bypasses.get("fixture_rift").expect("fixture_rift");
    assert_eq!(
        rift.icon_frame, None,
        "a bypass without an icon_frame field"
    );
    assert!(!gateway.always_active);
    assert!(rift.always_active);

    assert_eq!(gateway.icon_frame, Some(25));
}

#[test]
fn a_flag_colour_has_the_games_name_without_the_code_under_it() {
    let colour = "= { flag = rgb { 1 2 3 } map = rgb { 4 5 6 } ship = rgb { 7 8 9 } }";
    let (_dir, gd) = common::hand_written(&[
        ("common/defines/00_fx.txt", ""),
        (
            "flags/colors.txt",
            &format!("colors = {{ named {colour}\nmod_red {colour} }}"),
        ),
        (
            "localisation/english/colours_l_english.yml",
            "\u{feff}l_english:\n FLAG_COLOR_named: \"Volatile Mote Orange\\n§g#A73900§!\"\n",
        ),
    ]);
    let labels: Vec<(String, Option<String>)> = (gd.empires.colors.entries.iter())
        .map(|c| MapColor::new(c, &gd.loc))
        .map(|view| (view.name, view.label))
        .collect();
    assert_eq!(
        labels,
        [
            ("mod_red".to_owned(), None),
            ("named".to_owned(), Some("Volatile Mote Orange".to_owned())),
        ]
    );
}

#[test]
fn defines_survive_trailing_comments() {
    let gd = common::cached_fixture();
    assert_eq!(gd.drawing.border.system_radius, 40.0);
    assert_eq!(gd.drawing.border.hyperlane_thickness, 15.0);
    assert_eq!(gd.drawing.border.influence_max_distance_factor, 1.5);
    assert_eq!(gd.drawing.border.ownerless_system_radius, 28.0);
    assert_eq!(
        gd.drawing.border.ownerless_hyperlane_thickness, 20.0,
        "absent, so vanilla's"
    );
    assert_eq!(
        gd.drawing.border.ownerless_influence_max_distance_factor,
        1.88
    );
    assert_eq!(gd.drawing.border.moon_scale, 0.65);
    assert_eq!(gd.drawing.border.name_min_width, 80.0);
}

#[test]
fn a_name_width_of_zero_or_less_keeps_the_default() {
    for written in ["0", "-5"] {
        let (_dir, gd) = common::hand_written(&[(
            "common/defines/00_defines.txt",
            &format!("NGraphics = {{ MAPNAME_BORDER_MIN_SIZE = {written} }}"),
        )]);
        assert_eq!(
            gd.drawing.border.name_min_width, 100.0,
            "written as {written}"
        );
    }
}

#[test]
fn resolver_distinguishes_orbital_from_colonizable_and_unknown() {
    let gd = common::cached_fixture();
    assert_eq!(
        DetailsResolver::deposit_produces(gd, "d_glow_2"),
        Some(vec![("glow".to_owned(), 2.0)])
    );
    assert_eq!(
        DetailsResolver::deposit_produces(gd, "d_fixture_blocker"),
        None
    );
    assert_eq!(DetailsResolver::deposit_produces(gd, "d_unknown"), None);

    assert_eq!(
        DetailsResolver::planet_habitable(gd, "random_colonizable"),
        Some(true)
    );
    assert_eq!(
        DetailsResolver::planet_habitable(gd, "random_non_colonizable"),
        Some(false)
    );
    assert_eq!(DetailsResolver::planet_habitable(gd, "random"), None);
    assert_eq!(
        DetailsResolver::planet_habitable(gd, "ideal_planet_class"),
        Some(true)
    );
    assert_eq!(
        DetailsResolver::planet_habitable(gd, "pc_meadow"),
        Some(true)
    );
    assert_eq!(
        DetailsResolver::planet_habitable(gd, "pc_fixture_star"),
        Some(false)
    );
    assert_eq!(DetailsResolver::planet_habitable(gd, "pc_unknown"), None);
}

#[test]
fn vanilla_registries() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let sprites = &gd.drawing.sprites;
    assert!(sprites.len() >= 76, "{}", sprites.len());
    assert!(
        gd.bodies.deposits.len() >= 580,
        "{}",
        gd.bodies.deposits.len()
    );

    let asteroid_belts = &gd.bodies.asteroid_belts;
    assert!(
        asteroid_belts.get("rocky_asteroid_belt").is_some(),
        "{:?}",
        asteroid_belts.iter().map(|b| &b.key).collect::<Vec<_>>()
    );
    for init in gd.initializers.iter() {
        for belt in &init.asteroid_belts {
            assert!(
                asteroid_belts.get(&belt.kind).is_some(),
                "{} names undeclared belt kind {}",
                init.name,
                belt.kind
            );
        }
    }

    let planet_classes = &gd.bodies.planet_classes;
    assert_eq!(planet_classes.len(), 69, "{}", planet_classes.len());
    assert!(planet_classes.iter().all(|c| c.key.starts_with("pc_")));
    assert_eq!(
        gd.empires.colors.entries.len(),
        72,
        "{}",
        gd.empires.colors.entries.len()
    );

    let blue = gd.empires.colors.entries.get("blue").expect("blue");
    assert_eq!(blue.map, [46, 63, 153]);
    let view = MapColor::new(blue, &gd.loc);
    assert_eq!(view.map, "#2e3f99", "the view writes it as hex");
    assert_eq!(view.label.as_deref(), Some("UNE Blue"));

    let continental = planet_classes
        .get("pc_continental")
        .expect("pc_continental");
    assert!(continental.colonizable);
    let g_star = planet_classes.get("pc_g_star").expect("pc_g_star");
    assert!(g_star.star);

    let terraform_links = &gd.bodies.terraform_links;
    let candidate = |class: &str| terraform_links.candidate(class, &gd.bodies.static_modifiers);
    for class in ["pc_barren", "pc_barren_cold", "pc_gray_goo"] {
        assert_eq!(
            candidate(class),
            Some("terraforming_candidate".to_owned()),
            "{class}"
        );
    }
    assert_eq!(
        candidate("pc_frozen"),
        Some("frozen_terraforming_candidate".to_owned())
    );
    assert_eq!(
        candidate("pc_toxic"),
        Some("toxic_terraforming_candidate".to_owned())
    );
    for class in ["pc_continental", "pc_desert"] {
        assert_eq!(candidate(class), None, "{class}");
    }
    let requires = |modifier: &str, names: &[&str]| TerraformCandidateView {
        modifier: modifier.to_owned(),
        requires: names.iter().map(|&n| n.to_owned()).collect(),
    };
    assert_eq!(
        gd.terraform_candidate_views(),
        [
            requires("terraforming_candidate", &["Climate Restoration"]),
            requires(
                "frozen_terraforming_candidate",
                &["Climate Restoration", "Hydrocentric"]
            ),
            requires(
                "toxic_terraforming_candidate",
                &["Climate Restoration", "Detox or another condition"],
            ),
        ]
    );

    let energy_3 = gd.bodies.deposits.get("d_energy_3").expect("d_energy_3");
    assert_eq!(energy_3.produces, vec![("energy".to_owned(), 3.0)]);
    assert!(!energy_3.is_for_colonizable);

    let starbase_levels = &gd.structures.starbase_levels;
    let citadel = starbase_levels
        .get("starbase_level_citadel")
        .expect("starbase_level_citadel");
    assert_eq!(citadel.icon_frame, Some(5));
    let swarm = starbase_levels
        .get("starbase_level_swarm")
        .expect("starbase_level_swarm");
    assert_eq!(swarm.icon_frame, None);

    let corvette = gd.structures.ship_sizes.get("corvette").expect("corvette");
    assert_eq!(corvette.icon.as_deref(), Some("ship_size_military_1"));

    let bypasses = &gd.structures.bypasses;
    for (key, frame) in [
        ("gateway", 25),
        ("quantum_catapult", 25),
        ("shroud_tunnel", 25),
        ("wormhole", 12),
        ("starlit_wormhole", 59),
        ("lgate", 30),
        ("relay_bypass", 30),
    ] {
        let bypass = bypasses.get(key).unwrap_or_else(|| panic!("{key}"));
        assert_eq!(bypass.icon_frame, Some(frame), "{key}");
    }

    assert_eq!(gd.drawing.border.system_radius, 35.0);
    assert_eq!(gd.drawing.border.hyperlane_thickness, 20.0);
    assert_eq!(gd.drawing.border.influence_max_distance_factor, 1.88);
    assert_eq!(gd.drawing.border.ownerless_system_radius, 30.0);
    assert_eq!(gd.drawing.border.ownerless_hyperlane_thickness, 20.0);
    assert_eq!(
        gd.drawing.border.ownerless_influence_max_distance_factor,
        1.88
    );
    assert_eq!(gd.drawing.border.moon_scale, 0.7);
    assert_eq!(gd.drawing.border.name_min_width, 100.0);

    assert_eq!(
        sprites.resolve("GFX_planet_type_continental", None),
        Some((
            "gfx/interface/icons/planet_type_icons.dds".to_owned(),
            Some(4)
        ))
    );
    assert_eq!(sprites.frame_count("GFX_planet_type_continental"), Some(46));
    assert_eq!(
        sprites.resolve("GFX_resource_energy", None),
        Some(("gfx/interface/icons/resources/energy.dds".to_owned(), None))
    );
    eprintln!(
        "GFX_starbase_ship_size_small frame count: {:?}",
        sprites.frame_count("GFX_starbase_ship_size_small")
    );
}
