//! Partial rebuilds on a throwaway copy of the synthetic install: a
//! rebuilt registry says what a full load would say, the registries that
//! did not change are the same allocation, and which registry a changed
//! path belongs to.

use crate::common;
use sgf_core::paths::Case;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sgf_gamedata::scripts::ScenarioSystem;
use sgf_gamedata::views::GameDataSummary;
use sgf_gamedata::{GameData, RegistryKind};
use tempfile::TempDir;

use common::scripts::sys;

const SCENARIO: [ScenarioSystem<'static>; 3] = [
    sys(1, "empire_capital_init"),
    sys(2, "empire_colony_init"),
    sys(5, "basic_init_01"),
];

/// The systems the bypass readers reach: the two ends of the day-one pair
/// and one whose own initializer spawns a wormhole.
const BYPASSES: [ScenarioSystem<'static>; 3] = [
    sys(40, "wormhole_a_init"),
    sys(41, "wormhole_b_init"),
    sys(43, "tunnel_init"),
];

const INITIALIZERS: &str = "userdata/mod/one/common/solar_system_initializers/!one.txt";
const ENGLISH: &str = "userdata/mod/one/localisation/english/one_l_english.yml";
const EVENTS: &str = "userdata/mod/one/events/zz_fixture_events.txt";
const ON_ACTIONS: &str = "userdata/mod/one/common/on_actions/zz_fixture.txt";
const VARIABLES: &str = "install/common/scripted_variables/00_fixture.txt";

#[test]
fn rebuilding_the_initializers_says_what_a_full_load_says() {
    let tree = fixture_copy();
    let before = load(tree.path());
    append(
        &tree.path().join(INITIALIZERS),
        "\nreloaded_init = {\n\tclass = sc_sun\n\tusage = misc_system_init\n\tinit_effect = { set_star_flag = fixture_beacon }\n}\n",
    );

    let (rebuilt, replaced) = before.rebuild(&kinds([RegistryKind::Initializers]));
    let full = load(tree.path());

    assert!(
        rebuilt.initializers.get("reloaded_init").is_some(),
        "the appended initializer is missing"
    );
    assert_eq!(summary(&rebuilt), summary(&full));
    assert_eq!(
        rebuilt.scenario_owners(&SCENARIO),
        full.scenario_owners(&SCENARIO)
    );
    assert_eq!(
        rebuilt.system_scripts(1, Some("empire_capital_init"), None),
        full.system_scripts(1, Some("empire_capital_init"), None)
    );
    assert_eq!(
        rebuilt.scenario_bypasses(&BYPASSES),
        full.scenario_bypasses(&BYPASSES)
    );
    // The script index was built from the initializers just read: the new one's flag reaches
    // the fixture event that reads it.
    let scripts = rebuilt.system_scripts(9, Some("reloaded_init"), None);
    assert!(
        scripts.rows.iter().any(|r| r.name.contains("fixture")),
        "{:?}",
        scripts.rows.iter().map(|r| &r.name).collect::<Vec<_>>()
    );
    assert_eq!(scripts, full.system_scripts(9, Some("reloaded_init"), None));

    assert_eq!(
        replaced,
        kinds([
            RegistryKind::Initializers,
            RegistryKind::Scripts,
            RegistryKind::FlagCatalogue
        ])
    );
    assert!(!Arc::ptr_eq(&before.initializers, &rebuilt.initializers));
    assert!(!Arc::ptr_eq(&before.scripts, &rebuilt.scripts));
    assert!(!Arc::ptr_eq(
        &before.flag_catalogue,
        &rebuilt.flag_catalogue
    ));
    assert!(Arc::ptr_eq(&before.empires.colors, &rebuilt.empires.colors));
    assert!(Arc::ptr_eq(
        &before.bodies.deposits,
        &rebuilt.bodies.deposits
    ));
    assert!(Arc::ptr_eq(&before.loc, &rebuilt.loc));
}

#[test]
fn rebuilding_the_scripts_says_what_a_full_load_says_about_the_bypasses() {
    let tree = fixture_copy();
    let before = load(tree.path());
    append(
        &tree.path().join(EVENTS),
        "\nevent = {\n\tid = fixture.11\n\tis_triggered_only = yes\n\timmediate = {\n\t\tevery_system = {\n\t\t\tlimit = { has_star_flag = wh_a }\n\t\t\tspawn_megastructure = { type = gateway_final }\n\t\t}\n\t}\n}\n",
    );
    append(
        &tree.path().join(ON_ACTIONS),
        "\non_game_start = {\n\tevents = {\n\t\tfixture.11\n\t}\n}\n",
    );

    let (rebuilt, _) = before.rebuild(&kinds([RegistryKind::Scripts]));
    let full = load(tree.path());

    let found = rebuilt.scenario_bypasses(&BYPASSES);
    assert!(
        found.bypasses.iter().any(|b| b.system == 40
            && b.kind == sgf_gamedata::scripts::BypassKind::Gateway { ruined: false }),
        "the appended event's gateway is missing: {:#?}",
        found.bypasses,
    );
    assert_eq!(found, full.scenario_bypasses(&BYPASSES));
    assert_ne!(found, before.scenario_bypasses(&BYPASSES));
    assert_eq!(summary(&rebuilt), summary(&full));

    assert!(!Arc::ptr_eq(&before.scripts, &rebuilt.scripts));
    assert!(Arc::ptr_eq(&before.initializers, &rebuilt.initializers));
}

#[test]
fn rebuilding_the_scripts_reads_the_megastructures_again() {
    let (dir, before) = common::hand_written(&[
        (
            "common/megastructures/00_probe.txt",
            "probe_mega = {
	on_build_complete = {
		probe_effect = yes
	}
}
",
        ),
        (
            "common/scripted_effects/00_probe.txt",
            "probe_effect = {
	add_modifier = probe_mod_a
}
",
        ),
    ]);
    let effect = dir
        .path()
        .join("install/common/scripted_effects/00_probe.txt");
    fs::write(
        &effect,
        "probe_effect = {
	add_modifier = probe_mod_b
}
",
    )
    .expect("rewrite the effect");

    let kind = RegistryKind::classify(&before.layout, &effect);
    assert_eq!(kind, Some(RegistryKind::Scripts));
    let (rebuilt, _) = before.rebuild(&kinds([RegistryKind::Scripts]));
    let full = common::load_tree(
        &dir.path().join("install"),
        Some(&dir.path().join("user")),
        false,
    );

    let construction = |gd: &GameData| {
        let def = gd
            .structures
            .megastructures
            .get("probe_mega")
            .expect("probe_mega");
        format!("{:?}", def.construction.steps)
    };
    assert!(
        construction(&full).contains("probe_mod_b"),
        "{}",
        construction(&full)
    );
    assert_eq!(construction(&rebuilt), construction(&full));
    assert_eq!(
        rebuilt.structures.megastructures.iter().collect::<Vec<_>>(),
        full.structures.megastructures.iter().collect::<Vec<_>>()
    );
}

#[test]
fn rebuilding_the_scripts_reads_the_paragons_again() {
    let event = |name: &str| {
        format!(
            "country_event = {{
	id = probe.1
	immediate = {{
		create_species = {{ class = PROBE portrait = probe }}
		create_leader = {{
			name = {name}
			class = scientist
			tier = probe_tier
			species = last_created_species
			custom_description = probe_desc
			randomize_traits = no
			effect = {{ save_event_target_as = probe_leader }}
		}}
	}}
	option = {{ tag = hire_leader event_target:probe_leader = {{ set_owner = root }} }}
}}
"
        )
    };
    let (dir, before) = common::hand_written(&[
        (
            "common/leader_tiers/00_probe.txt",
            "probe_tier = { tier = 2 }\n",
        ),
        ("events/probe.txt", &event("probe_a")),
    ]);
    let listed = |gd: &GameData| {
        let views = gd.paragon_views();
        views.into_iter().map(|view| view.key).collect::<Vec<_>>()
    };
    assert_eq!(listed(&before), ["probe_a"]);

    let file = dir.path().join("install/events/probe.txt");
    fs::write(&file, event("probe_b")).expect("rewrite the event");
    let kind = RegistryKind::classify(&before.layout, &file);
    assert_eq!(kind, Some(RegistryKind::Scripts));
    let (rebuilt, _) = before.rebuild(&kinds([RegistryKind::Scripts]));
    assert_eq!(listed(&rebuilt), ["probe_b"]);
}

#[test]
fn rebuilding_the_localisation_says_what_a_full_load_says() {
    let tree = fixture_copy();
    let before = load(tree.path());
    append(
        &tree.path().join(ENGLISH),
        " reloaded_key:0 \"read again\"\n",
    );

    let (rebuilt, _) = before.rebuild(&kinds([RegistryKind::Localisation]));
    let full = load(tree.path());

    assert_eq!(
        rebuilt.loc.get("reloaded_key").as_deref(),
        Some("read again")
    );
    assert_eq!(summary(&rebuilt), summary(&full));
    assert_eq!(
        rebuilt.scenario_owners(&SCENARIO),
        full.scenario_owners(&SCENARIO)
    );
    assert_eq!(
        rebuilt.system_scripts(1, Some("empire_capital_init"), None),
        full.system_scripts(1, Some("empire_capital_init"), None)
    );

    assert!(!Arc::ptr_eq(&before.loc, &rebuilt.loc));
    assert!(Arc::ptr_eq(&before.initializers, &rebuilt.initializers));
    assert!(Arc::ptr_eq(&before.scripts, &rebuilt.scripts));
    assert!(Arc::ptr_eq(&before.empires.colors, &rebuilt.empires.colors));
}

#[test]
fn rebuilding_the_variables_rereads_everything_that_reads_them() {
    let tree = fixture_copy();
    let before = load(tree.path());
    let earlier = tree.path().join(VARIABLES).with_file_name("!fixture.txt");
    fs::write(earlier, "@FIXTURE_DISTRICTS = 5\n").expect("write fixture file");

    let (rebuilt, replaced) = before.rebuild(&kinds([RegistryKind::Variables]));
    let full = load(tree.path());

    let rare = ["d_fixture_rare".to_owned()];
    let effect = |gd: &GameData| gd.deposit_type_views(&rare)[0].effects[0].value;
    assert_eq!(effect(&before), 2.0);
    assert_eq!(effect(&rebuilt), 5.0);
    assert_eq!(
        rebuilt.deposit_type_views(&rare),
        full.deposit_type_views(&rare)
    );
    assert_eq!(summary(&rebuilt), summary(&full));
    assert_eq!(
        rebuilt.scenario_owners(&SCENARIO),
        full.scenario_owners(&SCENARIO)
    );
    assert!(replaced.contains(&RegistryKind::Variables));
    assert!(replaced.contains(&RegistryKind::Initializers));
    assert!(!Arc::ptr_eq(&before.variables, &rebuilt.variables));
    assert!(!Arc::ptr_eq(
        &before.bodies.deposits,
        &rebuilt.bodies.deposits
    ));
}

#[test]
fn rebuilding_the_galaxy_options_reads_a_new_size_and_nothing_else() {
    let tree = fixture_copy();
    let before = load(tree.path());
    fs::write(
        tree.path()
            .join("userdata/mod/one/map/setup_scenarios/zz_size.txt"),
        "setup_scenario = {\n\tname = \"fixture_size\"\n\tnum_stars = 900\n}\n",
    )
    .expect("write a size");

    let (rebuilt, replaced) = before.rebuild(&kinds([RegistryKind::GalaxyOptions]));
    let full = load(tree.path());

    let stars = |gd: &GameData| {
        GameDataSummary::from(gd)
            .largest_galaxy
            .map(|s| s.num_stars)
    };
    assert_eq!(stars(&rebuilt), Some(900));
    assert_ne!(stars(&before), Some(900));
    assert_eq!(summary(&rebuilt), summary(&full));
    assert_eq!(replaced, kinds([RegistryKind::GalaxyOptions]));
    assert!(Arc::ptr_eq(&before.initializers, &rebuilt.initializers));
    assert!(Arc::ptr_eq(
        &before.bodies.deposits,
        &rebuilt.bodies.deposits
    ));
    assert!(Arc::ptr_eq(&before.loc, &rebuilt.loc));
}

#[test]
fn a_reread_that_finds_nothing_keeps_the_old_registry_and_is_not_named_replaced() {
    let tree = fixture_copy();
    let before = load(tree.path());
    fs::remove_file(tree.path().join("install/flags/colors.txt")).expect("remove the colours");

    let (rebuilt, replaced) = before.rebuild(&kinds([RegistryKind::Colors]));

    assert!(replaced.is_empty(), "{replaced:?}");
    assert!(Arc::ptr_eq(&before.empires.colors, &rebuilt.empires.colors));
    assert!(
        rebuilt
            .diagnostics
            .iter()
            .any(|d| d.kind() == "rebuild_failed"),
        "{:?}",
        rebuilt.diagnostics
    );
}

#[test]
fn a_reread_that_fails_again_reports_once_what_it_found() {
    let tree = fixture_copy();
    let before = load(tree.path());
    let colors = tree.path().join("install/flags/colors.txt");
    fs::write(&colors, "colors = {\n").expect("break the colours");

    let (once, _) = before.rebuild(&kinds([RegistryKind::Colors]));
    let (twice, replaced) = once.rebuild(&kinds([RegistryKind::Colors]));

    assert!(replaced.is_empty(), "{replaced:?}");
    let kinds: Vec<&str> = twice
        .diagnostics
        .iter()
        .filter(|d| d.kind() == "rebuild_failed" || d.to_string().contains("colors.txt"))
        .map(|d| d.kind())
        .collect();
    assert_eq!(
        kinds,
        ["parse_error", "rebuild_failed"],
        "{:?}",
        twice.diagnostics
    );
}

#[test]
fn a_changed_path_names_the_registry_that_reads_it() {
    let tree = fixture_copy();
    let gd = load(tree.path());
    let install = tree.path().join("install");
    let one = tree.path().join("userdata/mod/one");

    let table: [(PathBuf, Option<RegistryKind>); 25] = [
        (
            install.join("common/terraform/00_links.txt"),
            Some(RegistryKind::Definitions),
        ),
        (
            install.join("common/game_rules/00_rules.txt"),
            Some(RegistryKind::Definitions),
        ),
        (
            install.join("map/galaxy/00_shapes.txt"),
            Some(RegistryKind::GalaxyOptions),
        ),
        (
            one.join("map/setup_scenarios/shared.txt"),
            Some(RegistryKind::GalaxyOptions),
        ),
        (
            install.join("common/deposits/00_fixture.txt"),
            Some(RegistryKind::Definitions),
        ),
        (
            one.join("common/star_classes/randomizers/zz_lists.txt"),
            Some(RegistryKind::Definitions),
        ),
        (
            install.join("common/defines/00_defines.txt"),
            Some(RegistryKind::Definitions),
        ),
        (
            install.join("common/scripted_variables/00_fixture.txt"),
            Some(RegistryKind::Variables),
        ),
        (
            install.join("common/solar_system_initializers/00_a.txt"),
            Some(RegistryKind::Initializers),
        ),
        (
            one.join("common/solar_system_initializers/nested/nested_init.txt"),
            Some(RegistryKind::Initializers),
        ),
        (
            one.join("common/inline_scripts/fx/bodies.txt"),
            Some(RegistryKind::Definitions),
        ),
        (
            one.join("common/scripted_effects/zz_countries.txt"),
            Some(RegistryKind::Scripts),
        ),
        (
            one.join("events/zz_fixture_events.txt"),
            Some(RegistryKind::Scripts),
        ),
        (
            one.join("common/on_actions/zz_fixture.txt"),
            Some(RegistryKind::Scripts),
        ),
        (
            install.join("prescripted_countries/00_fixture.txt"),
            Some(RegistryKind::Scripts),
        ),
        (
            install.join("common/country_types/00_types.txt"),
            Some(RegistryKind::CountryTypes),
        ),
        (
            install.join("common/bypass/00_fixture.txt"),
            Some(RegistryKind::Bypasses),
        ),
        (install.join("flags/colors.txt"), Some(RegistryKind::Colors)),
        (
            install.join("flags/pointy/flag_pointy_9.dds"),
            Some(RegistryKind::Flags),
        ),
        (
            install.join("localisation/english/a_l_english.yml"),
            Some(RegistryKind::Localisation),
        ),
        (
            install.join("localisation/german/a_l_german.yml"),
            Some(RegistryKind::Localisation),
        ),
        (
            PathBuf::from(install.display().to_string().to_uppercase())
                .join("COMMON/COUNTRY_TYPES/00_TYPES.TXT"),
            match Case::HERE {
                Case::Blind => Some(RegistryKind::CountryTypes),
                Case::Sensitive => None,
            },
        ),
        (
            install.join("common/solar_system_initializers/00_a.txt.tmp"),
            None,
        ),
        (install.join("gfx/map/star_classes/g_star.dds"), None),
        (
            tree.path().join("elsewhere/common/country_types/99.txt"),
            None,
        ),
    ];

    for (path, want) in table {
        assert_eq!(
            RegistryKind::classify(&gd.layout, &path),
            want,
            "{}",
            path.display()
        );
    }
}

#[test]
fn a_changed_model_star_lighting_or_sprite_file_names_the_graphics() {
    let tree = fixture_copy();
    let gd = load(tree.path());
    let install = tree.path().join("install");
    let one = tree.path().join("userdata/mod/one");

    for path in [
        install.join("gfx/models/megastructures/x.asset"),
        install.join("gfx/models/megastructures/x.gfx"),
        install.join("gfx/models/megastructures/x.mesh"),
        install.join("gfx/models/megastructures/x_diffuse.dds"),
        one.join("gfx/models/planets/Y.ASSET"),
        install.join("gfx/worldgfx/x.txt"),
        install.join("interface/x.gfx"),
        one.join("interface/nested/y.gfx"),
    ] {
        assert_eq!(
            RegistryKind::classify(&gd.layout, &path).map(RegistryKind::as_str),
            Some("graphics"),
            "{}",
            path.display()
        );
    }
}

#[test]
fn rebuilding_the_graphics_reads_the_sprites_again() {
    let tree = fixture_copy();
    let before = load(tree.path());
    let gfx = tree.path().join("install/interface/00_fixture.gfx");
    append(
        &gfx,
        "
spriteTypes = {
	spriteType = {
		name = \"GFX_reloaded\"
		texturefile = \"gfx/interface/icons/reloaded.dds\"
	}
}
",
    );

    let kind = RegistryKind::classify(&before.layout, &gfx).expect("a registry reads .gfx files");
    let (rebuilt, replaced) = before.rebuild(&kinds([kind]));
    let full = load(tree.path());

    let reloaded = |gd: &GameData| gd.drawing.sprites.resolve("GFX_reloaded", None);
    assert_eq!(before.drawing.sprites.resolve("GFX_reloaded", None), None);
    assert!(reloaded(&rebuilt).is_some());
    assert_eq!(reloaded(&rebuilt), reloaded(&full));
    assert_eq!(summary(&rebuilt), summary(&full));
    assert_eq!(replaced, kinds([kind]));
    assert!(Arc::ptr_eq(&before.scripts, &rebuilt.scripts));
    assert!(Arc::ptr_eq(&before.loc, &rebuilt.loc));
}

/// The diagnostics a rebuild merges keep no order a full load promises, so
/// both lists are sorted before they are compared.
fn summary(gd: &GameData) -> GameDataSummary {
    let mut summary = GameDataSummary::from(gd);
    summary.diagnostics.sort_by(|a, b| {
        (a.kind.clone(), a.message.to_string()).cmp(&(b.kind.clone(), b.message.to_string()))
    });
    summary
}

fn kinds<const N: usize>(kinds: [RegistryKind; N]) -> BTreeSet<RegistryKind> {
    kinds.into_iter().collect()
}

fn load(tree: &Path) -> GameData {
    common::load_tree(&tree.join("install"), Some(&tree.join("userdata")), true)
}

fn fixture_copy() -> TempDir {
    let tree = tempfile::tempdir().expect("temp dir");
    copy_dir(&common::fixture("install"), &tree.path().join("install"));
    copy_dir(&common::fixture("userdata"), &tree.path().join("userdata"));
    tree
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create dir");
    for entry in fs::read_dir(from).expect("read dir").flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy file");
        }
    }
}

fn append(file: &Path, text: &str) {
    let mut bytes = fs::read(file).expect("read fixture file");
    bytes.extend_from_slice(text.as_bytes());
    fs::write(file, bytes).expect("write fixture file");
}
