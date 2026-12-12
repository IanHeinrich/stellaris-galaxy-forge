//! The flag catalogue: every flag a hand-written install and a mod over it set, test or remove,
//! with where, in which object and to what end, then the real install when this machine has
//! one.

use crate::common;

use sgf_gamedata::GameData;
use sgf_gamedata::flag_catalogue::view::{FlagSiteView, FlagView};
use sgf_gamedata::flag_catalogue::{
    FlagAction, FlagGroup, FlagLevel, FlagTemplate, Lasts, TestRole,
};

const LOCALISATION: &str = "\u{feff}l_english:\n fx.1.name:0 \"The Signal\"\n fx.1.a:0 \"Answer it\"\n precursor_fx:0 \"Fx Builders\"\n fx_category:0 \"Strange Readings\"\n";

const EVENTS: &str = "namespace = fx
country_event = {
	id = fx.1
	title = fx.1.name
	trigger = {
		has_country_flag = fx_allowed
		NOT = { has_country_flag = fx_blocked }
	}
	immediate = {
		set_global_flag = @marker_flag
		set_global_flag = signal_sent
		if = { limit = { has_star_flag = precursor_fx } }
		remove_country_flag = fx_allowed
		remove_country_flag = fx_only_removed
	}
	option = {
		name = fx.1.a
		set_country_flag = fx_chosen
		set_timed_country_flag = { flag = fx_cooldown days = 360 }
		set_timed_country_flag = { flag = fx_month_cooldown months = 3 }
		set_timed_country_flag = { flag = fx_long_cooldown years = 2 }
		set_timed_country_flag = { flag = fx_random_cooldown days = { 10 20 } }
	}
}
";

const ANOMALIES: &str = "fx_category = {
	desc = fx_category_desc
	spawn_chance = {
		modifier = { factor = 0 has_planet_flag = fx_weighted }
	}
}
";

const INITIALIZERS: &str = "fx_init = {
	class = \"sc_g\"
	flags = { fx_star_marker }
	planet = { class = pc_desert flags = { fx_planet_marker } }
}
";

const EFFECTS: &str = "fx_spawn_effect = {
	random_system = { limit = { has_star_flag = fx_spawn_here } }
	set_star_flag = empire_cluster
	set_country_flag = fx_stage_$STAGE$
	set_country_flag = fx_prospected@from
}
fx_stage_check = {
	if = { limit = { has_country_flag = fx_stage_2 } }
}
";

fn hand_written() -> (tempfile::TempDir, GameData) {
    common::hand_written(&[
        ("localisation/english/fx_l_english.yml", LOCALISATION),
        (
            "common/scripted_variables/fx_variables.txt",
            "@marker_flag = fx_marked\n",
        ),
        ("events/fx_events.txt", EVENTS),
        ("common/anomalies/fx_categories.txt", ANOMALIES),
        ("common/solar_system_initializers/fx_init.txt", INITIALIZERS),
        (
            "common/governments/civics/fx_civics.txt",
            "civic_fx = {\n\tflags = { fx_civic_flag }\n}\n",
        ),
        ("common/scripted_effects/fx_effects.txt", EFFECTS),
        (
            "common/precursor_civilizations/00_fx.txt",
            "precursor_fx = {\n}\n",
        ),
    ])
}

fn flag(gd: &GameData, level: FlagLevel, name: &str) -> FlagView {
    gd.flag(level, name)
        .unwrap_or_else(|| panic!("{level:?} {name} is catalogued"))
}

fn only_site(view: &FlagView) -> &FlagSiteView {
    assert_eq!(view.sites.len(), 1, "{view:?}");
    &view.sites[0]
}

fn names(gd: &GameData, level: FlagLevel, group: &FlagGroup) -> Vec<String> {
    gd.flags_in(level, group)
        .into_iter()
        .map(|row| row.name)
        .collect()
}

fn found(gd: &GameData, level: FlagLevel, text: &str) -> Vec<String> {
    gd.search_flags(level, text)
        .into_iter()
        .map(|row| row.name)
        .collect()
}

fn test(role: Option<TestRole>) -> FlagAction {
    FlagAction::Test { role }
}

#[test]
fn each_test_has_the_role_of_the_nearest_block_that_gives_one() {
    let (_dir, gd) = common::hand_written(&[(
        "common/decisions/fx_roles.txt",
        "fx_decision = {
	potential = {
		has_country_flag = r_allows
		NOT = { has_country_flag = r_not }
		NOR = { has_country_flag = r_nor }
		NAND = { has_country_flag = r_nand has_country_flag = r_nand_other }
		NOT = { NOT = { has_country_flag = r_twice } }
		if = { limit = { has_country_flag = r_if } has_country_flag = r_then }
		any_owned_planet = { has_planet_flag = r_scoped }
	}
	ai_weight = { modifier = { factor = 0 NOT = { has_country_flag = r_weighs } } }
	effect = { if = { limit = { has_country_flag = r_effect } } }
}
",
    )]);
    let role = |level: FlagLevel, name: &str| only_site(&flag(&gd, level, name)).action.clone();
    for (name, want) in [
        ("r_allows", Some(TestRole::Allows)),
        ("r_not", Some(TestRole::Blocks)),
        ("r_nor", Some(TestRole::Blocks)),
        ("r_nand", Some(TestRole::Blocks)),
        ("r_twice", Some(TestRole::Allows)),
        ("r_if", None),
        ("r_then", Some(TestRole::Allows)),
        ("r_weighs", Some(TestRole::Weights)),
        ("r_effect", None),
    ] {
        assert_eq!(role(FlagLevel::Country, name), test(want), "{name}");
    }
    assert_eq!(
        role(FlagLevel::Planet, "r_scoped"),
        test(Some(TestRole::Allows))
    );
    let site = only_site(&flag(&gd, FlagLevel::Country, "r_allows")).clone();
    assert_eq!(
        (site.object.kind.as_str(), site.object.key.as_str()),
        ("common/decisions", "fx_decision")
    );
}

#[test]
fn an_inline_script_is_one_object_and_a_bom_hides_no_file_variable() {
    let (_dir, gd) = common::hand_written(&[
        (
            "common/inline_scripts/fx/marks.txt",
            "set_star_flag = r_inline\nif = { limit = { has_star_flag = r_inline_test } }\n",
        ),
        (
            "common/scripted_effects/fx_bom.txt",
            "\u{feff}@mark = r_bom\nfx_bom_effect = { set_star_flag = @mark }\n",
        ),
    ]);
    for name in ["r_inline", "r_inline_test"] {
        let site = only_site(&flag(&gd, FlagLevel::System, name)).clone();
        assert_eq!(
            (site.object.kind.as_str(), site.object.key.as_str()),
            ("common/inline_scripts/fx", "fx/marks"),
            "{name}"
        );
    }
    let bom = flag(&gd, FlagLevel::System, "r_bom");
    assert_eq!(only_site(&bom).variable.as_deref(), Some("@mark"));
}

#[test]
fn a_flag_is_set_only_tested_or_only_removed() {
    let (_dir, gd) = hand_written();

    assert!(flag(&gd, FlagLevel::Country, "fx_chosen").set);
    let allowed = flag(&gd, FlagLevel::Country, "fx_allowed");
    assert!(!allowed.set, "a remove does not set it");
    assert_eq!(
        allowed
            .sites
            .iter()
            .map(|site| site.action.clone())
            .collect::<Vec<_>>(),
        [test(Some(TestRole::Allows)), FlagAction::Remove]
    );
    assert_eq!(
        only_site(&flag(&gd, FlagLevel::Country, "fx_blocked")).action,
        test(Some(TestRole::Blocks))
    );
    let weighted = flag(&gd, FlagLevel::Planet, "fx_weighted");
    let site = only_site(&weighted);
    assert_eq!(site.action, test(Some(TestRole::Weights)));
    assert_eq!(
        (
            site.object.kind.as_str(),
            site.object.key.as_str(),
            site.object.label.as_deref()
        ),
        ("common/anomalies", "fx_category", Some("Strange Readings"))
    );
    assert_eq!(site.at.display, "common/anomalies/fx_categories.txt:4");
    assert_eq!(site.at.layer, "vanilla");

    assert!(!flag(&gd, FlagLevel::Country, "fx_only_removed").set);
    assert_eq!(
        names(&gd, FlagLevel::Country, &FlagGroup::OnlyTested),
        ["fx_allowed", "fx_blocked"],
        "fx_stage_2 is set by the fx_stage_$STAGE$ template, and fx_only_removed is never tested"
    );
    assert_eq!(
        names(&gd, FlagLevel::Country, &FlagGroup::SetByEvent),
        [
            "fx_chosen",
            "fx_cooldown",
            "fx_long_cooldown",
            "fx_month_cooldown",
            "fx_random_cooldown"
        ]
    );
}

#[test]
fn an_event_flag_takes_the_events_title_and_its_options_text_and_lasts_as_written() {
    let (_dir, gd) = hand_written();
    let chosen = flag(&gd, FlagLevel::Country, "fx_chosen");
    assert_eq!(chosen.label, "The Signal");
    let site = only_site(&chosen);
    assert_eq!(site.object.kind, "events");
    assert_eq!(site.object.key, "fx.1");
    assert_eq!(site.option.as_deref(), Some("Answer it"));
    assert_eq!(
        site.action,
        FlagAction::Set {
            lasts: Lasts::Permanent
        }
    );

    let lasts = |name: &str| match &only_site(&flag(&gd, FlagLevel::Country, name)).action {
        FlagAction::Set { lasts } => *lasts,
        other => panic!("{name} is set, not {other:?}"),
    };
    assert_eq!(lasts("fx_cooldown"), Lasts::Days { days: 360 });
    assert_eq!(lasts("fx_month_cooldown"), Lasts::Days { days: 90 });
    assert_eq!(lasts("fx_long_cooldown"), Lasts::Days { days: 720 });
    assert_eq!(lasts("fx_random_cooldown"), Lasts::Varies);

    let allowed = flag(&gd, FlagLevel::Country, "fx_allowed");
    assert_eq!(
        allowed.label, "fx_allowed",
        "nothing sets it, so it reads as its name"
    );
    assert_eq!(allowed.hint, None);
    assert_eq!(
        flag(&gd, FlagLevel::System, "precursor_fx").hint.as_deref(),
        Some("Fx Builders")
    );
}

#[test]
fn initializer_and_civic_flags_blocks_set_flags_at_their_level() {
    let (_dir, gd) = hand_written();
    for (level, name, kind, key) in [
        (
            FlagLevel::System,
            "fx_star_marker",
            "common/solar_system_initializers",
            "fx_init",
        ),
        (
            FlagLevel::Planet,
            "fx_planet_marker",
            "common/solar_system_initializers",
            "fx_init",
        ),
        (
            FlagLevel::Country,
            "fx_civic_flag",
            "common/governments/civics",
            "civic_fx",
        ),
    ] {
        let view = flag(&gd, level, name);
        assert!(view.set, "{name}");
        let site = only_site(&view);
        assert_eq!(
            (site.object.kind.as_str(), site.object.key.as_str()),
            (kind, key)
        );
    }
    assert!(
        gd.flag(FlagLevel::System, "sc_g").is_none(),
        "only the flags list names flags"
    );
}

#[test]
fn names_from_variables_and_templates_are_resolved_or_kept_as_templates() {
    let (_dir, gd) = hand_written();
    let marked = flag(&gd, FlagLevel::Global, "fx_marked");
    assert_eq!(only_site(&marked).variable.as_deref(), Some("@marker_flag"));

    let stage = flag(&gd, FlagLevel::Country, "fx_stage_2");
    assert!(stage.set);
    assert_eq!(stage.templates, ["fx_stage_$STAGE$"]);
    assert_eq!(
        flag(&gd, FlagLevel::Country, "fx_stage_$STAGE$").template,
        Some(FlagTemplate::Parameter)
    );
    assert_eq!(
        flag(&gd, FlagLevel::Country, "fx_prospected@from").template,
        Some(FlagTemplate::Scoped {
            base: "fx_prospected".to_owned(),
            scope: "from".to_owned()
        })
    );
}

#[test]
fn search_finds_a_flag_by_part_of_its_name_or_its_label_starts_first() {
    let (_dir, gd) = hand_written();
    assert_eq!(
        found(&gd, FlagLevel::Country, "FX_STAGE"),
        ["fx_stage_$STAGE$", "fx_stage_2"]
    );
    assert_eq!(found(&gd, FlagLevel::System, "cluster"), ["empire_cluster"]);
    assert_eq!(found(&gd, FlagLevel::System, "builders"), ["precursor_fx"]);
    assert_eq!(
        found(&gd, FlagLevel::Global, "signal"),
        ["signal_sent", "fx_marked"],
        "a name that starts with it before a label that holds it"
    );
}

#[test]
fn precursor_regions_and_spawn_markers_are_grouped_from_what_the_scripts_do() {
    let (_dir, gd) = hand_written();
    let regions = gd.flags_in(FlagLevel::System, &FlagGroup::PrecursorRegions);
    assert_eq!(regions.len(), 1);
    assert_eq!(regions[0].name, "precursor_fx");
    assert_eq!(regions[0].label, "Fx Builders");
    assert!(regions[0].set, "galaxy generation sets it");
    assert_eq!(
        names(&gd, FlagLevel::System, &FlagGroup::SpawnMarkers),
        ["fx_spawn_here"]
    );
    assert_eq!(
        names(&gd, FlagLevel::System, &FlagGroup::OnlyTested),
        ["fx_spawn_here"]
    );
    let groups: Vec<FlagGroup> = gd
        .flag_groups(FlagLevel::System)
        .into_iter()
        .map(|count| count.group)
        .collect();
    assert_eq!(
        groups,
        [
            FlagGroup::PrecursorRegions,
            FlagGroup::SpawnMarkers,
            FlagGroup::OnlyTested
        ]
    );
}

#[test]
fn a_mods_flags_are_grouped_under_the_mod() {
    let (dir, _) = hand_written();
    let user = dir.path().join("user");
    common::playset(
        &user,
        &[(
            "fx_mod",
            &[(
                "events/fx_mod_events.txt",
                "namespace = fxm\nevent = {\n\tid = fxm.1\n\timmediate = {\n\t\tset_country_flag = fx_mod_flag\n\t\tset_country_flag = fx_chosen\n\t}\n}\n",
            )],
        )],
    );
    let gd = common::load_tree(&dir.path().join("install"), Some(&user), true);
    let group = FlagGroup::Mod {
        name: "fx_mod".to_owned(),
    };
    assert!(
        gd.flag_groups(FlagLevel::Country)
            .iter()
            .any(|count| count.group == group && count.count == 2)
    );
    let rows = gd.flags_in(FlagLevel::Country, &group);
    let found: Vec<(&str, Vec<&str>)> = rows
        .iter()
        .map(|row| {
            (
                row.name.as_str(),
                row.sources.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("fx_chosen", vec!["vanilla", "fx_mod"]),
            ("fx_mod_flag", vec!["fx_mod"]),
        ]
    );
    let site = only_site(&flag(&gd, FlagLevel::Country, "fx_mod_flag")).clone();
    assert_eq!(site.at.layer, "fx_mod");
    assert_eq!(site.at.display, "events/fx_mod_events.txt:5");
}

#[test]
fn an_event_a_mod_redefines_in_another_file_keeps_only_the_mods_flags() {
    let (dir, _) = hand_written();
    let user = dir.path().join("user");
    common::playset(
        &user,
        &[(
            "fx_override",
            &[(
                "events/fx_override.txt",
                "namespace = fx\ncountry_event = {\n\tid = fx.1\n\ttitle = fx.1.name\n\toption = { name = fx.1.a set_country_flag = fx_overridden }\n}\n",
            )],
        )],
    );
    let gd = common::load_tree(&dir.path().join("install"), Some(&user), true);
    for name in ["fx_chosen", "fx_cooldown", "fx_allowed"] {
        assert!(
            gd.flag(FlagLevel::Country, name).is_none(),
            "{name} was only in vanilla's fx.1"
        );
    }
    let site = only_site(&flag(&gd, FlagLevel::Country, "fx_overridden")).clone();
    assert_eq!(site.at.layer, "fx_override");
    assert_eq!(site.object.key, "fx.1");
    assert!(
        gd.flag(FlagLevel::Planet, "fx_weighted").is_some(),
        "the other objects keep their flags"
    );
}

#[test]
fn the_real_install_names_the_precursor_regions_and_its_spawn_markers() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let regions = gd.flags_in(FlagLevel::System, &FlagGroup::PrecursorRegions);
    let vultaum = regions
        .iter()
        .find(|row| row.name == "precursor_1")
        .expect("precursor_1 is a region");
    assert_eq!(vultaum.label, "Vultaum");
    assert_eq!(regions.len(), gd.precursor_views().len());
    assert!(
        names(gd, FlagLevel::System, &FlagGroup::SpawnMarkers)
            .iter()
            .any(|name| name == "empire_cluster")
    );
    assert!(found(gd, FlagLevel::System, "cluster").contains(&"empire_cluster".to_owned()));
    assert_eq!(
        found(gd, FlagLevel::System, "Vultaum")
            .first()
            .map(String::as_str),
        Some("precursor_1")
    );
    assert!(gd.flag_catalogue.count(FlagLevel::Country) > 1000);
    assert!(
        gd.flag_groups(FlagLevel::Country)
            .iter()
            .all(|count| !matches!(count.group, FlagGroup::Mod { .. })),
        "the install is read without mods"
    );
}
