//! The rest of what the planet page reads from the install: variables, modifiers, colony
//! types, models and classes, on the fixture install and then on the real one.

use crate::common;

use std::fs;

use image::GenericImageView;
use sgf_core::ops::ClassChange;
use sgf_gamedata::choices::modifier::ModifierCategory;
use sgf_gamedata::views::PlanetClassView;

#[test]
fn a_global_variable_resolves_inside_an_initializer() {
    let (_dir, gd) = common::hand_written(&[
        ("common/scripted_variables/00_gaps.txt", "@moon_gap = 12\n"),
        (
            "common/solar_system_initializers/00_gap.txt",
            "gap_init = {\n\tclass = sc_g\n\tplanet = {\n\t\tclass = pc_barren\n\t\torbit_distance = @moon_gap\n\t}\n}\n",
        ),
        ("localisation/english/gap_l_english.yml", "l_english:\n"),
    ]);
    let init = gd.initializers.get("gap_init").expect("gap_init");
    assert_eq!(init.planets[0].orbit(), Some(12.0));
}

#[test]
fn install_scripted_variables_resolve() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    assert_eq!(gd.variables.get("SR_SMALL"), Some("0.05"));
    assert_eq!(gd.variables.get("DISTRICTS_FROM_SR_DEPOSITS"), Some("3"));
    let caverns = gd
        .deposit_type_view("d_crystalline_caverns")
        .expect("d_crystalline_caverns");
    assert_eq!(caverns.effects[0].value, 3.0);
}

#[test]
fn install_planet_modifier_goes_through_its_static_modifier() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let pm = gd
        .modifier_view("pm_abundant_geothermal_activity")
        .expect("pm_abundant_geothermal_activity");
    assert_eq!(pm.name, "Abundant Geothermal Activity");
    assert_eq!(
        pm.static_modifier.as_deref(),
        Some("abundant_geothermal_activity")
    );
    assert_eq!(
        pm.icon.as_deref(),
        Some("icon:planet_modifiers/pm_drilling_for_gas.dds")
    );
    assert_eq!(
        pm.icon_frame.as_deref(),
        Some("sprite:GFX_modifier_frames#1")
    );
    assert!(
        pm.effects
            .iter()
            .any(|e| e.text == "+4 Max Generator Districts"),
        "{:?}",
        pm.effects
    );

    let timed = gd
        .modifier_view("abundant_geothermal_activity")
        .expect("a timed modifier names its static modifier");
    assert_eq!(timed.effects, pm.effects);
    assert!(gd.modifier_view("pm_nowhere").is_none());

    let (_dir, textures) = common::temp_textures();
    for key in [pm.icon.unwrap(), pm.icon_frame.unwrap()] {
        let view = gd.texture(&textures, &key);
        assert!(view.error.is_none() && view.width > 0, "{view:?}");
    }
}

#[test]
fn install_colony_type_has_a_name_and_an_icon() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let views = gd.colony_type_views(&["col_fe_colony".to_owned(), "col_nowhere".to_owned()]);
    let [fe] = views.as_slice() else {
        panic!("{views:?}");
    };
    assert_eq!(fe.name, "Fallen Empire Colony");
    assert_eq!(
        fe.icon.as_deref(),
        Some("sprite:GFX_colony_type_normal_colony")
    );
    let (_dir, textures) = common::temp_textures();
    let view = gd.texture(&textures, fe.icon.as_deref().unwrap());
    assert!(view.error.is_none() && view.width > 0, "{view:?}");
}

#[test]
fn install_deposit_art_decodes_and_the_fallbacks_exist() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let (_dir, textures) = common::temp_textures();
    for key in [
        "deposit:d_bubbling_swamp",
        "sprite:GFX_deposit_unknown",
        "sprite:GFX_deposit_blocker_unknown",
    ] {
        let png = gd
            .texture_png(&textures, key)
            .unwrap_or_else(|e| panic!("{key}: {e}"));
        let image = image::load_from_memory(&png).expect("valid PNG");
        assert_eq!(image.dimensions(), (98, 75), "{key}");
    }
    assert!(fs::read_dir(textures.cache_dir()).unwrap().count() >= 3);
}

#[test]
fn real_modifier_choices_offer_features_candidates_and_planet_modifiers() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let choices = gd.modifier_choices();
    let find = |modifier: &str| {
        choices
            .iter()
            .find(|c| c.modifier == modifier)
            .unwrap_or_else(|| panic!("{modifier} is offered"))
    };
    let poor = find("mineral_poor");
    assert_eq!(poor.feature.as_deref(), Some("pm_mineral_poor"));
    assert_eq!(poor.category, ModifierCategory::Feature);
    assert_eq!(poor.view.key, "pm_mineral_poor");
    assert!(!poor.view.effects.is_empty());
    assert_eq!(
        find("terraforming_candidate").category,
        ModifierCategory::Terraforming
    );
    assert!(
        choices.iter().all(|c| c.feature.is_some()
            || c.view.icon.is_some()
            || c.category == ModifierCategory::Terraforming),
        "every plain modifier has its planet modifier icon"
    );
    let keys: std::collections::HashSet<(&str, Option<&str>)> = choices
        .iter()
        .map(|c| (c.modifier.as_str(), c.feature.as_deref()))
        .collect();
    assert_eq!(keys.len(), choices.len(), "each choice once");
    for empire_wide in [
        "difficulty_admiral",
        "food_crisis",
        "ai_fleet",
        "ship_graveyard",
    ] {
        assert!(
            !choices.iter().any(|c| c.modifier == empire_wide),
            "{empire_wide} is not offered"
        );
    }
    assert!((600..1200).contains(&choices.len()), "{}", choices.len());
}

/// A planet-icon modifier with no effects is offered when a scripted effect adds it beside the
/// planet flags it marks, with those flags as its callers bind them; one added alone, or set
/// by no such effect, is not.
#[test]
fn a_marker_modifier_is_offered_with_the_flags_set_beside_it() {
    let icon = "icon = \"gfx/interface/icons/planet_modifiers/pm_fx.dds\"";
    let statics = format!(
        "fx_candidate_ore = {{
	{icon}
	icon_frame = 1
}}
         fx_candidate_gas = {{
	{icon}
	icon_frame = 3
}}
         fx_candidate_marked = {{
	{icon}
	icon_frame = 1
}}
         fx_lone_marker = {{
	{icon}
	icon_frame = 1
}}
         fx_rich = {{
	{icon}
	icon_frame = 1
	planet_jobs_produces_mult = 0.1
}}
"
    );
    let (_dir, gd) = common::hand_written(&[
        ("common/static_modifiers/00_fx.txt", &statics),
        (
            "common/scripted_effects/00_fx_marks.txt",
            "@fx_flag = fx_candidate
             fx_mark_candidate = {
             	set_planet_flag = @fx_flag
             	set_planet_flag = fx_candidate_$kind$
             	add_modifier = {
		modifier = fx_candidate_$kind$
	}
             }
             fx_mark_system = {
             	every_system_planet = {
             		limit = { is_asteroid = yes }
             		fx_mark_candidate = { kind = $kind$ }
             	}
             }
             fx_setup = {
             	fx_mark_system = { kind = ore }
             	random_system_planet = {
		fx_mark_candidate = { kind = gas }
	}
             }
             fx_enrich = {
             	set_planet_flag = fx_rich_planet
             	add_modifier = { modifier = fx_rich }
             }
",
        ),
        (
            "events/fx_events.txt",
            "namespace = fx
             planet_event = {
             	id = fx.1
             	is_triggered_only = yes
             	hide_window = yes
             	immediate = {
		add_modifier = { modifier = fx_candidate_marked days = 360 }
	}
             }
",
        ),
    ]);
    let choices = gd.modifier_choices();
    let flags = |modifier: &str| {
        choices
            .iter()
            .find(|c| c.modifier == modifier)
            .map(|c| (c.category, c.flags.clone()))
    };
    assert_eq!(
        flags("fx_candidate_ore"),
        Some((
            ModifierCategory::Positive,
            vec!["fx_candidate".to_owned(), "fx_candidate_ore".to_owned()]
        ))
    );
    assert_eq!(
        flags("fx_candidate_gas"),
        Some((
            ModifierCategory::Negative,
            vec!["fx_candidate".to_owned(), "fx_candidate_gas".to_owned()]
        ))
    );
    assert_eq!(flags("fx_rich"), Some((ModifierCategory::Positive, vec![])));
    assert_eq!(flags("fx_candidate_marked"), None);
    assert_eq!(flags("fx_lone_marker"), None);
}

/// Gigastructural Engineering's asteroid industry candidates, with the flags its build check
/// tests. Runs with `SGF_PLAYSET=1` when the enabled mods include Giga.
#[test]
fn gigas_asteroid_candidates_are_offered_with_their_flags() {
    let Some(gd) = common::giga() else {
        return;
    };
    let choices = gd.modifier_choices();
    for kind in [
        "alloys",
        "consumer_goods",
        "energy",
        "food",
        "supertensiles",
    ] {
        let modifier = format!("giga_asteroid_industry_candidate_{kind}");
        let choice = choices
            .iter()
            .find(|c| c.modifier == modifier)
            .unwrap_or_else(|| panic!("{modifier} is offered"));
        assert_eq!(
            choice.flags,
            [
                "giga_asteroid_industry_candidate".to_owned(),
                modifier.clone()
            ]
        );
    }
    assert!(
        !choices
            .iter()
            .any(|c| c.modifier == "giga_asteroid_industry_candidate_marked")
    );
}

/// Every landscape with art, named by the class of its key where there is one, then what a
/// script gives a planet with no art of its own; a sky variant, a ground layer, a parameter
/// and a sprite are not landscapes.
#[test]
fn landscapes_come_from_the_art_and_the_scripts() {
    const ART: &str = "install/gfx/portraits/environments";
    let art = |file: &str| format!("{}/{file}", ART.strip_prefix("install/").expect("a prefix"));
    let files = [
        "pc_nuked_sky.dds",
        "pc_nuked_sky02.dds",
        "pc_nuked_l01.dds",
        "pc_junkheap_sky.dds",
        "pc_ringworld_sky.dds",
    ]
    .map(art);
    let mut install: Vec<(&str, &str)> = files.iter().map(|f| (f.as_str(), "")).collect();
    install.extend([
        (
            "common/planet_classes/00.txt",
            "pc_nuked = { entity = nuked_planet }\npc_ringworld_tech = { picture = pc_ringworld }\npc_ringworld_seam = { picture = pc_ringworld }\n",
        ),
        (
            "localisation/english/planets_l_english.yml",
            "l_english:\n pc_nuked:0 \"Tomb World\"\n",
        ),
        (
            "common/scripted_effects/00.txt",
            "junk = { set_planet_entity = { entity = x picture = pc_junkheap } }\ndome = { set_planet_entity = { entity = x picture = pc_mod_dome } }\nany = { set_planet_entity = { entity = x picture = $PICTURE$ } }\ncalled = { show = { PICTURE = GFX_evt_dome } }\n",
        ),
    ]);
    let (_dir, gd) = common::hand_written(&install);
    let choices = gd.planet_landscape_choices();
    let rows: Vec<(&str, &str, Vec<&str>)> = choices
        .iter()
        .map(|c| {
            (
                c.landscape.as_str(),
                c.label.as_str(),
                c.classes.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("pc_junkheap", "Junkheap", vec![]),
            (
                "pc_ringworld",
                "Ringworld",
                vec!["pc_ringworld_seam", "pc_ringworld_tech"]
            ),
            ("pc_nuked", "Tomb World", vec!["pc_nuked"]),
            ("pc_mod_dome", "Mod Dome", vec![]),
        ]
    );
}

#[test]
fn real_landscapes_are_the_ones_the_install_has_art_for() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let choices = gd.planet_landscape_choices();
    let find = |key: &str| {
        choices
            .iter()
            .find(|c| c.landscape == key)
            .unwrap_or_else(|| panic!("{key} is offered"))
    };
    assert_eq!(find("pc_nuked").label, "Tomb World");
    assert_eq!(find("pc_junkheap").label, "Junkheap");
    assert_eq!(find("pc_gaia").classes, ["pc_gaia"]);
    assert!(
        find("pc_g_star")
            .classes
            .iter()
            .any(|class| class == "pc_g_star")
    );
    let labels: std::collections::HashSet<&str> =
        choices.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels.len(), choices.len(), "each label once");
    assert!((40..120).contains(&choices.len()), "{}", choices.len());
}

#[test]
fn real_planet_models_offer_the_looks_the_install_gives_planets() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let models = gd.planet_model_choices();
    let find = |entity: &str| {
        models
            .iter()
            .find(|m| m.entity == entity)
            .unwrap_or_else(|| panic!("{entity} is offered"))
    };
    let paradise = find("ocean_paradise_planet_01_entity");
    assert_eq!(paradise.label, "Ocean Paradise");
    assert_eq!(paradise.classes, ["pc_ocean"]);
    let earth = find("desert_planet_earth_entity");
    assert!(earth.label.starts_with("Earth ("), "{}", earth.label);
    assert_eq!(earth.classes, ["pc_desert"]);
    assert_eq!(
        find("previously_terraformed_planet_entity").classes,
        ["pc_continental"]
    );
    assert_eq!(find("gas_giant_02_entity").label, "Gas Giant 2");
    for left_out in [
        "m_star_class_star_entity",
        "infernal_system_crisis_star_entity",
        "pc_molten",
        "habitat_phase_03_entity",
        "ringworld_habitable_entity_01_entity",
        "invisible_turret_entity",
    ] {
        assert!(
            !models
                .iter()
                .any(|m| m.entity == left_out && m.star.is_none()),
            "{left_out} is not offered to a planet"
        );
    }
    assert!(
        models.iter().all(|m| m
            .entity
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')),
        "every model is named outright"
    );
    let labels: std::collections::HashSet<&str> = models.iter().map(|m| m.label.as_str()).collect();
    assert_eq!(labels.len(), models.len(), "each label once");
    assert!((30..120).contains(&models.len()), "{}", models.len());
}

/// The five models tried in the game that show on a star of another type, and what hides one.
#[test]
fn install_star_models_are_those_that_show_on_a_star() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let models: Vec<(String, Vec<String>)> = (gd.planet_model_choices().into_iter())
        .filter(|m| m.star == Some(true))
        .map(|m| (m.entity, m.classes))
        .collect();
    let of = |entity: &str, classes: &[&str]| {
        let classes = classes.iter().map(|&c| c.to_owned()).collect();
        (entity.to_owned(), classes)
    };
    assert_eq!(
        models,
        [
            of("black_hole_entity", &["pc_black_hole"]),
            of("infernal_system_crisis_star_entity", &[]),
            of("neutron_star_entity", &["pc_neutron_star"]),
            of("pulsar_entity", &["pc_pulsar"]),
            of("toxoid_star_class_star_entity", &["pc_toxoid_star"]),
        ]
    );

    let stars = gd.session_star_classes();
    for hiding in [
        "ocean_paradise_planet_01_entity",
        "gas_giant_01_entity",
        "t_star_class_star_entity",
    ] {
        assert!(stars.hides("pc_g_star", hiding), "{hiding}");
        assert!(stars.hides("pc_rift_star", hiding), "{hiding}");
        assert!(!stars.hides("pc_t_star", hiding), "{hiding}");
        assert!(!stars.hides("pc_protostar", hiding), "{hiding}");
        assert!(!stars.hides("pc_of_a_mod_off", hiding), "{hiding}");
    }
    for shown in ["pulsar_entity", "m_star_class_star_entity", "from_a_mod"] {
        assert!(!stars.hides("pc_g_star", shown), "{shown}");
    }
}

/// A mod's star class and a model its scripts set are offered where they attach something to the
/// star, and are read from the install.
#[test]
fn a_star_model_is_one_that_attaches_something() {
    let class = |key: &str, entity: &str, star: &str| {
        format!("{key} = {{\n\tentity = \"{entity}\"\n\t{star}\n}}\n")
    };
    let classes = [
        class("pc_plain_star", "plain_star_entity", "star = yes"),
        class("pc_ringing_star", "ringing_star_entity", "star = yes"),
        class(
            "pc_dim_star",
            "dim_star_entity",
            "star = yes\n\tstar_gfx = no",
        ),
        class(
            "pc_torn_star",
            "torn_star_entity",
            "star = yes\n\tstar_gfx = no\n\tastral_rift_gfx = yes",
        ),
        class("pc_rock", "rock", "colonizable = yes"),
    ]
    .concat();
    let entity = |name: &str, more: &str| {
        format!("entity = {{\n\tname = \"{name}\"\n\tpdxmesh = \"ball\"\n\t{more}\n}}\n")
    };
    let rays = "attach = { \"root\" = \"rays_entity\" }";
    let assets = [
        entity("plain_star_entity", ""),
        entity("ringing_star_entity", rays),
        entity("dim_star_entity", rays),
        entity("torn_star_entity", rays),
        entity("crisis_star_entity", rays),
        entity("small_star_entity", ""),
        entity("rock_01_entity", ""),
        entity("painted_rock_entity", ""),
        entity("rays_entity", ""),
    ]
    .concat();
    let sets = |name: &str| format!("\tset_planet_entity = {{ entity = \"{name}\" }}\n");
    let script = format!(
        "paint = {{\n{}{}{}}}\n",
        sets("crisis_star_entity"),
        sets("small_star_entity"),
        sets("painted_rock_entity"),
    );
    let (_dir, gd) = common::hand_written(&[
        ("common/planet_classes/00_x.txt", classes.as_str()),
        ("gfx/models/planets/x.asset", assets.as_str()),
        ("common/scripted_effects/00_x.txt", script.as_str()),
    ]);
    let models: Vec<(String, Option<bool>)> = (gd.planet_model_choices().into_iter())
        .map(|m| (m.entity, m.star))
        .collect();
    let of = |entity: &str, star| (entity.to_owned(), star);
    assert_eq!(
        models,
        [
            of("painted_rock_entity", None),
            of("crisis_star_entity", Some(true)),
            of("ringing_star_entity", Some(true)),
        ]
    );
    let mut own: Vec<(String, Option<String>)> = (gd.planet_class_views().into_iter())
        .filter(|class| class.star)
        .map(|class| (class.key, class.star_model))
        .collect();
    let own_of = |key: &str, model: Option<&str>| (key.to_owned(), model.map(str::to_owned));
    own.sort();
    assert_eq!(
        own,
        [
            own_of("pc_dim_star", None),
            own_of("pc_plain_star", None),
            own_of("pc_ringing_star", Some("ringing_star_entity")),
            own_of("pc_torn_star", None),
        ]
    );
    let stars = gd.session_star_classes();
    for hiding in ["rock_01_entity", "painted_rock_entity"] {
        assert!(stars.hides("pc_plain_star", hiding), "{hiding}");
        assert!(stars.hides("pc_torn_star", hiding), "{hiding}");
        assert!(!stars.hides("pc_dim_star", hiding), "{hiding}");
    }
    assert!(!stars.hides("pc_plain_star", "crisis_star_entity"));
    assert!(!stars.hides("pc_torn_star", "torn_star_entity"));

    let marked = |of: fn(&PlanetClassView) -> Option<bool>| -> Vec<String> {
        (gd.planet_class_views().into_iter())
            .filter(|class| of(class) == Some(true))
            .map(|class| class.key)
            .collect()
    };
    assert_eq!(marked(|class| class.draws_as_planet), ["pc_dim_star"]);
    assert_eq!(marked(|class| class.astral_rift), ["pc_torn_star"]);
}

/// Which save planets each class may be given to, from the install's flags, and how many
/// models its `.asset` files number for it.
#[test]
fn install_planet_classes_say_who_may_take_them_and_their_models() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let rule = |class: &str| {
        let rule = gd.planet_class_rule(class).expect(class);
        (rule.change, rule.models)
    };
    for class in ["pc_desert", "pc_continental", "pc_nuked", "pc_gaia"] {
        assert_eq!(rule(class).0, ClassChange::Any, "{class}");
    }
    for class in [
        "pc_barren",
        "pc_gas_giant",
        "pc_asteroid",
        "pc_volcanic",
        "pc_city",
        "pc_hive",
        "pc_machine",
        "pc_gray_goo",
        "pc_infested",
        "pc_ai",
        "pc_shrouded",
    ] {
        assert_eq!(rule(class).0, ClassChange::Uncolonised, "{class}");
    }
    for class in [
        "pc_g_star",
        "pc_black_hole",
        "pc_pulsar",
        "pc_neutron_star",
        "pc_ringworld_seam_damaged",
        "pc_ringworld_tech",
        "pc_astral_scar",
    ] {
        assert_eq!(rule(class).0, ClassChange::Never, "{class}");
    }
    for class in [
        "pc_habitat",
        "pc_ringworld_habitable",
        "pc_shattered_ring_habitable",
        "pc_cosmogenesis_world",
        "pc_ark",
    ] {
        let change = rule(class).0;
        assert!(matches!(change, ClassChange::Structure(_)), "{class}");
    }
    assert_eq!(rule("pc_continental").1, 4);
    assert_eq!(rule("pc_barren").1, 3);
    assert_eq!(rule("pc_gas_giant").1, 5);
    assert_eq!(rule("pc_nuked").1, 1);
    assert_eq!(rule("pc_ice_asteroid").1, 1);
    assert!(gd.planet_class_rule("pc_no_such_class").is_none());
}

#[test]
fn install_views_of_several_keys_come_in_order_and_leave_the_unknown_out() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let keys = |keys: &[&str]| -> Vec<String> { keys.iter().map(|k| (*k).to_owned()).collect() };

    let deposits = gd.deposit_type_views(&keys(&[
        "d_massive_glacier",
        "d_no_such_deposit",
        "d_energy_3",
    ]));
    let found: Vec<&str> = deposits.iter().map(|d| d.key.as_str()).collect();
    assert_eq!(found, ["d_massive_glacier", "d_energy_3"]);

    let modifiers = gd.modifier_views(&keys(&[
        "pm_abundant_geothermal_activity",
        "pm_no_such_modifier",
        "abundant_geothermal_activity",
    ]));
    let [planet, timed] = modifiers.as_slice() else {
        panic!("{modifiers:?}");
    };
    assert_eq!(
        planet.static_modifier.as_deref(),
        Some("abundant_geothermal_activity")
    );
    assert_eq!(
        planet.name, timed.name,
        "the pm_ key shares its static modifier's name"
    );
}
