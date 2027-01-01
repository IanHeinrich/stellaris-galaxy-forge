//! The game-data IPC commands end to end, through the mock runtime: each one answers empty
//! without game data and with data once the install is loaded. What the data says is the
//! gamedata crate's to test.
use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value, json};
use sgf_app_lib::state::game_data::GameDataState;
use sgf_app_lib::watch;
use sgf_core::library::{UserDir, UserDirSource};
use sgf_core::validate::{Issue, IssueCode};
use sgf_core::views::{EditResult, ErrorKind};
use sgf_gamedata::install::layers::Layer;
use sgf_gamedata::textures::TextureView;
use sgf_gamedata::views::{
    FlagParts, GameDataSummary, InitializerDefinition, InitializerView, PaintModView,
};
use tauri::Manager;

use crate::common;
use common::{SAMPLE, SAMPLE_45, have_install, install_version, invoke, kind, webview};

/// `%ADJECTIVE% Protectors` as the save writes it: a format key over two variables.
fn cyggan_protectors() -> Value {
    json!({
        "key": "%ADJECTIVE%",
        "literal": false,
        "variables": [
            {
                "name": "adjective",
                "value": { "key": "SPEC_Cyggan", "literal": false, "variables": [] },
            },
            {
                "name": "1",
                "value": { "key": "Protectors", "literal": true, "variables": [] },
            },
        ],
    })
}

/// The commands that answer with a list, with arguments that make the list non-empty once the
/// install is loaded.
fn list_commands() -> Vec<(&'static str, Value)> {
    vec![
        ("get_star_classes", json!({})),
        ("get_deposits", json!({})),
        (
            "get_deposit_choices",
            json!({ "class": "pc_arctic", "size": 15, "moon": false, "deposits": [] }),
        ),
        (
            "get_deposit_types",
            json!({ "keys": ["d_massive_glacier"] }),
        ),
        ("get_modifier_choices", json!({})),
        ("get_system_modifier_choices", json!({ "present": [] })),
        (
            "get_anomaly_choices",
            json!({ "class": "pc_asteroid", "size": 5, "moon": false }),
        ),
        ("get_dig_site_choices", json!({})),
        ("get_planet_models", json!({})),
        ("get_planet_landscapes", json!({})),
        (
            "get_modifiers",
            json!({ "keys": ["pm_abundant_geothermal_activity"] }),
        ),
        ("get_colony_types", json!({ "keys": ["col_fe_colony"] })),
        ("get_bypasses", json!({})),
        ("get_initializers", json!({})),
        ("get_galaxy_shapes", json!({})),
        ("get_precursors", json!({})),
        ("get_pre_ftl_ages", json!({})),
        ("get_map_colors", json!({})),
        ("get_planet_classes", json!({})),
        ("get_terraform_candidates", json!({})),
        ("get_starbase_levels", json!({})),
        ("get_megastructure_types", json!({})),
        ("get_ambient_object_types", json!({})),
        ("get_ship_sizes", json!({})),
        ("get_country_types", json!({})),
        ("get_strategic_resources", json!({})),
        ("get_relic_defs", json!({})),
        ("get_leader_classes", json!({})),
        ("get_leader_traits", json!({})),
        ("get_species_traits", json!({})),
        ("get_leader_tiers", json!({})),
        ("get_council_positions", json!({})),
        ("get_ethics", json!({})),
        ("get_authorities", json!({})),
        ("get_civics", json!({})),
        ("get_technologies", json!({})),
        ("get_resource_icons", json!({})),
    ]
}

#[test]
fn game_data_commands_degrade_without_an_install() {
    let w = webview();
    common::open(&w, SAMPLE);

    for (command, args) in list_commands() {
        let list: Vec<Value> = invoke(&w, command, args)
            .unwrap_or_else(|e| panic!("{command} refused: {}", e.message));
        assert!(list.is_empty(), "{command}: {list:?}");
    }
    let lgate_mods: Vec<Value> =
        invoke(&w, "get_lgate_outcome_mods", json!({})).expect("lgate outcome mods");
    assert!(lgate_mods.is_empty());
    let flag_parts: FlagParts = invoke(&w, "get_flag_parts", json!({})).expect("flag parts");
    assert!(flag_parts.emblems.is_empty() && flag_parts.backgrounds.is_empty());
    let source: Option<String> =
        invoke(&w, "get_map_color_source", json!({})).expect("map colour source");
    assert_eq!(source, None);
    let font: Option<String> = invoke(&w, "get_map_font", json!({})).expect("map font");
    assert_eq!(font, None);

    let names: HashMap<String, String> =
        invoke(&w, "get_names", json!({ "keys": ["NAME_Sol"] })).expect("names");
    assert!(names.is_empty(), "{names:?}");
    let raw: HashMap<String, String> =
        invoke(&w, "get_raw_names", json!({ "keys": ["STAR_NAME_1_OF_2"] })).expect("raw names");
    assert!(raw.is_empty(), "{raw:?}");
    let texts: HashMap<String, String> = invoke(
        &w,
        "get_game_texts",
        json!({ "keys": ["gateway_0_MEGASTRUCTURE_DETAILS"] }),
    )
    .expect("game texts");
    assert!(texts.is_empty(), "{texts:?}");
    let resolved: Vec<String> = invoke(
        &w,
        "resolve_names",
        json!({ "names": [cyggan_protectors()] }),
    )
    .expect("names resolve without game data");
    assert_eq!(resolved, ["SPEC_Cyggan Protectors"], "the save's stand-in");

    let textures: Vec<TextureView> = invoke(
        &w,
        "get_textures",
        json!({ "keys": ["star_class:g_star", "nonsense"] }),
    )
    .expect("textures never fail the call");
    assert_eq!(textures.len(), 2);
    for t in &textures {
        assert!(t.error.is_some(), "{t:?}");
        assert_eq!(t.png_base64, None);
    }
    assert_eq!(textures[0].key, "star_class:g_star");

    let paint: Option<PaintModView> =
        invoke(&w, "paint_mod", json!({})).expect("the launcher's files, or none");
    if let Some(dir) = paint.and_then(|p| p.scenarios_dir) {
        assert!(dir.ends_with("setup_scenarios"), "{dir}");
    }

    let summary: Option<GameDataSummary> =
        invoke(&w, "game_data_summary", json!({})).expect("summary");
    assert_eq!(summary, None);
    invoke::<()>(&w, "unload_game_data", json!({})).expect("unload with nothing loaded");
    invoke::<()>(&w, "resume_auto_reload", json!({})).expect("resume with nothing loaded");

    let err = invoke::<GameDataSummary>(
        &w,
        "load_game_data",
        json!({ "installPath": "no/such/install" }),
    )
    .expect_err("a directory without common/ is not an install");
    assert_eq!(err.kind, ErrorKind::NoInstall);
    assert!(
        err.message.to_string().contains("no/such/install"),
        "{}",
        err.message
    );
    let summary: Option<GameDataSummary> =
        invoke(&w, "game_data_summary", json!({})).expect("summary");
    assert_eq!(summary, None, "a failed load leaves nothing loaded");
}

#[test]
fn game_data_commands_answer_with_the_install() {
    let Some((w, _)) = common::with_game_data(SAMPLE) else {
        return;
    };

    for (command, args) in list_commands() {
        let list: Vec<Value> = invoke(&w, command, args)
            .unwrap_or_else(|e| panic!("{command} refused: {}", e.message));
        assert!(!list.is_empty(), "{command} answered empty");
    }
    invoke::<Vec<Value>>(&w, "get_lgate_outcome_mods", json!({})).expect("lgate outcome mods");
    let flag_parts: FlagParts = invoke(&w, "get_flag_parts", json!({})).expect("flag parts");
    assert!(!flag_parts.emblems.is_empty() && !flag_parts.backgrounds.is_empty());
    invoke::<Option<String>>(&w, "get_map_color_source", json!({})).expect("map colour source");
    let font: Option<String> = invoke(&w, "get_map_font", json!({})).expect("map font");
    assert!(
        font.is_some_and(|f| !f.is_empty()),
        "the install's map font"
    );

    let names: HashMap<String, String> = invoke(
        &w,
        "get_names",
        json!({ "keys": ["NAME_Sol", "NAME_no_such_key"] }),
    )
    .expect("names");
    assert_eq!(names.get("NAME_Sol").map(String::as_str), Some("Sol"));
    assert_eq!(names.len(), 1, "only the keys that resolved: {names:?}");
    let resolved: Vec<String> = invoke(
        &w,
        "resolve_names",
        json!({ "names": [cyggan_protectors()] }),
    )
    .expect("resolve names");
    assert_eq!(resolved, ["Cyggan Protectors"]);

    let textures: Vec<TextureView> = invoke(
        &w,
        "get_textures",
        json!({ "keys": ["star_class:g_star", "nonsense"] }),
    )
    .expect("textures");
    assert_eq!(textures.len(), 2);
    assert_eq!(textures[0].error, None, "{:?}", textures[0].error);
    assert!(textures[0].width > 0 && textures[0].height > 0);
    assert!(
        textures[0]
            .png_base64
            .as_deref()
            .is_some_and(|b| b.starts_with("iVBORw0KGgo")),
        "base64 PNG"
    );
    assert!(textures[1].error.is_some());
}

#[test]
fn game_texts_keep_the_games_markup() {
    let Some((w, _)) = common::with_game_data(SAMPLE) else {
        return;
    };

    let texts: HashMap<String, String> = invoke(
        &w,
        "get_game_texts",
        json!({ "keys": ["gateway_0_MEGASTRUCTURE_DETAILS", "NO_SUCH_TEXT"] }),
    )
    .expect("game texts");
    let text = texts
        .get("gateway_0_MEGASTRUCTURE_DETAILS")
        .expect("the gateway's details text");
    assert!(text.contains("§YGateways§!"), "colour codes stay: {text}");
    assert_eq!(texts.len(), 1, "only the keys that resolved: {texts:?}");

    let types: Vec<Value> =
        invoke(&w, "get_megastructure_types", json!({})).expect("megastructure types");
    let think_tank = types
        .iter()
        .find(|t| t["key"] == "think_tank_3")
        .expect("think_tank_3");
    assert!(think_tank["country_effects"].is_array(), "{think_tank}");
    assert!(think_tank["offer"].is_object(), "{think_tank}");

    let objects: Vec<Value> =
        invoke(&w, "get_ambient_object_types", json!({})).expect("ambient object types");
    assert!(
        objects.iter().any(|o| o["portrait"].is_string()),
        "some objects have a portrait"
    );
}

#[test]
fn raw_names_keep_their_references_unexpanded() {
    let Some((w, _)) = common::with_game_data(SAMPLE_45) else {
        return;
    };

    let raw: HashMap<String, String> = invoke(
        &w,
        "get_raw_names",
        json!({ "keys": ["STAR_NAME_1_OF_2", "NO_SUCH_KEY"] }),
    )
    .expect("raw names");
    assert_eq!(raw.len(), 1, "only the keys the localisation has: {raw:?}");
    let text = raw.get("STAR_NAME_1_OF_2").expect("STAR_NAME_1_OF_2");
    assert!(text.contains("$NAME$"), "{text}");
}

#[test]
fn game_data_loads_reports_unloads_and_survives_a_failed_load() {
    if !have_install() {
        return;
    }
    let w = webview();
    common::open(&w, SAMPLE);

    let summary: GameDataSummary =
        invoke(&w, "load_game_data", json!({ "mods": false })).expect("load game data");
    assert_eq!(summary.version, install_version());
    assert_eq!(summary.generation, 1, "the first load");
    assert!(
        summary.watch.watching >= 1,
        "the install, and a root per loaded mod"
    );
    assert_eq!(summary.watch.reason, None, "every root is watched");
    let initializers: Vec<InitializerView> =
        invoke(&w, "get_initializers", json!({})).expect("initializers");
    assert_eq!(initializers.len(), summary.initializers as usize);
    let again: Option<GameDataSummary> =
        invoke(&w, "game_data_summary", json!({})).expect("summary");
    assert_eq!(again.as_ref(), Some(&summary));

    let err = invoke::<GameDataSummary>(
        &w,
        "load_game_data",
        json!({ "installPath": "no/such/install" }),
    )
    .expect_err("a directory without common/ is not an install");
    assert_eq!(err.kind, ErrorKind::NoInstall);
    let after: Option<GameDataSummary> =
        invoke(&w, "game_data_summary", json!({})).expect("summary");
    assert_eq!(
        after.as_ref(),
        Some(&summary),
        "a failed load leaves the data loaded and the watcher running"
    );

    invoke::<()>(&w, "unload_game_data", json!({})).expect("unload");
    invoke::<()>(&w, "resume_auto_reload", json!({})).expect("resume with the watcher stopped");
    let summary: Option<GameDataSummary> =
        invoke(&w, "game_data_summary", json!({})).expect("summary");
    assert_eq!(summary, None);
    let names: HashMap<String, String> =
        invoke(&w, "get_names", json!({ "keys": ["NAME_Sol"] })).expect("names");
    assert!(names.is_empty());
}

/// The guide's front page and the pages under it are the app's links. A host or a path that
/// only starts with the same letters is not.
#[test]
fn the_guide_and_its_pages_are_links_the_app_opens() {
    use sgf_app_lib::links::{GUIDE_URL, is_ours};

    assert!(is_ours(GUIDE_URL));
    assert!(is_ours(&format!("{GUIDE_URL}safety/issues#overlapping")));
    for url in [
        "https://ianheinrich.github.io/stellaris-galaxy-forge",
        "https://ianheinrich.github.io/stellaris-galaxy-forge.evil/",
        "https://ianheinrich.github.io/",
        "http://ianheinrich.github.io/stellaris-galaxy-forge/",
        "https://ianheinrich.github.io.evil.com/stellaris-galaxy-forge/",
        "https://evil.com/https://ianheinrich.github.io/stellaris-galaxy-forge/",
    ] {
        assert!(!is_ours(url), "{url}");
        assert_eq!(
            kind(invoke::<()>(&webview(), "open_url", json!({ "url": url }))),
            ErrorKind::NotFound,
            "{url}"
        );
    }
}

/// A language's folder of app text is a link the app opens; a path that only starts the same,
/// or reaches past the folder, is not.
#[test]
fn a_languages_app_text_on_github_is_a_link_the_app_opens() {
    use sgf_app_lib::links::{LOCALES_URL, is_ours};

    assert!(is_ours(&format!("{LOCALES_URL}zh-Hans")));
    assert!(is_ours(&format!("{LOCALES_URL}ru")));
    for url in [
        LOCALES_URL.to_owned(),
        format!("{LOCALES_URL}ru/../../../../secrets"),
        format!("{LOCALES_URL}ru?x=1"),
        "https://github.com/IanHeinrich/stellaris-galaxy-forge/tree/main/app/src/localesru".into(),
        format!("https://evil.com/{LOCALES_URL}ru"),
    ] {
        assert!(!is_ours(&url), "{url}");
        assert_eq!(
            kind(invoke::<()>(&webview(), "open_url", json!({ "url": url }))),
            ErrorKind::NotFound,
            "{url}"
        );
    }
}

#[test]
fn a_page_of_the_stellaris_wiki_is_a_link_the_app_opens() {
    use sgf_app_lib::links::{WIKI_URL, is_ours};

    assert!(is_ours(&format!(
        "{WIKI_URL}Weapon_components#:~:text=Gamma%20Lasers"
    )));
    assert!(!is_ours("https://stellaris.paradoxwikis.com.evil.com/"));
}

#[test]
fn an_issue_on_github_is_a_link_the_app_opens() {
    use sgf_app_lib::links::{ISSUES_URL, is_ours};

    assert!(is_ours(&format!("{ISSUES_URL}317")));
    for url in [
        ISSUES_URL.to_owned(),
        format!("{ISSUES_URL}317/edit"),
        format!("{ISSUES_URL}new"),
        format!("https://evil.com/{ISSUES_URL}317"),
    ] {
        assert!(!is_ours(&url), "{url}");
        assert_eq!(
            kind(invoke::<()>(&webview(), "open_url", json!({ "url": url }))),
            ErrorKind::NotFound,
            "{url}"
        );
    }
}

/// The shell opens a link or a file only from the lists it holds, and refuses the rest before
/// anything is handed to the system.
#[test]
fn a_link_or_a_file_outside_the_apps_lists_is_not_opened() {
    let w = webview();
    assert_eq!(
        kind(invoke::<()>(
            &w,
            "open_url",
            json!({ "url": "https://example.com/" })
        )),
        ErrorKind::NotFound
    );
    assert_eq!(
        kind(invoke::<()>(
            &w,
            "open_script",
            json!({ "path": common::SCENARIO, "reveal": false })
        )),
        ErrorKind::Op,
        "no game data, no script index, and no scenario open"
    );

    let Some((w, _)) = common::with_game_data(SAMPLE) else {
        return;
    };
    assert_eq!(
        kind(invoke::<()>(
            &w,
            "open_script",
            json!({ "path": SAMPLE, "reveal": false })
        )),
        ErrorKind::NotFound,
        "a save is not a file of the loaded game data"
    );
}

/// A root the watcher cannot hold is named in the summary instead of being counted out.
#[test]
fn a_root_that_cannot_be_watched_is_named_in_the_summary() {
    let dir = tempfile::tempdir().expect("tempdir");
    let install = dir.path().join("install");
    std::fs::create_dir_all(install.join("common")).expect("common");
    std::fs::create_dir_all(install.join("localisation")).expect("localisation");
    let w = webview();

    let summary: GameDataSummary = invoke(
        &w,
        "load_game_data",
        json!({ "installPath": install.to_string_lossy(), "mods": false }),
    )
    .expect("load the seeded install");
    assert_eq!(summary.watch.watching, 1, "the install's own root");
    assert_eq!(summary.watch.reason, None);

    let app = w.app_handle();
    let state = app.state::<GameDataState>();
    let mut degraded = (*state.loaded().expect("the loaded game data")).clone();
    degraded.layout.layers.push(Layer {
        name: "gone".to_owned(),
        root: dir.path().join("no-such-mod"),
        replace_paths: Vec::new(),
    });
    let degraded = Arc::new(degraded);
    state.store(Some(Arc::clone(&degraded)));
    watch::start(app, &degraded);

    let summary: Option<GameDataSummary> =
        invoke(&w, "game_data_summary", json!({})).expect("summary");
    let watched = summary.expect("game data is loaded").watch;
    assert_eq!(watched.watching, 1, "the install is watched as before");
    let reason = watched.reason.expect("the root that could not be watched");
    assert!(reason.to_string().contains("no-such-mod"), "{reason}");
}

/// An install whose defines put a system's inner radius 50 past its outermost belt: a belt
/// added far out grows the inner radius by that offset, whether the game data loaded after
/// the save opened or before.
#[test]
fn an_op_sizes_the_system_by_the_loaded_installs_defines() {
    let dir = tempfile::tempdir().expect("temp dir");
    let install = common::hand_written(
        dir.path(),
        &[(
            "common/defines/00_defines.txt",
            "NGameplay = {\n\tSYSTEM_INNER_RADIUS_OFFSET = 50\n}\n",
        )],
    );
    let far_belt = json!({ "op": {
        "type": "AddBelt", "system": 1, "kind": "rocky_asteroid_belt", "radius": 1000.0
    } });
    let grown = |w: &_| {
        let result: EditResult = invoke(w, "apply_op", far_belt.clone()).expect("the belt");
        result.entry.description
    };

    let w = common::opened(SAMPLE_45);
    invoke::<Value>(
        &w,
        "load_game_data",
        json!({ "installPath": install, "mods": false }),
    )
    .unwrap_or_else(|e| panic!("load game data: {}", e.message));
    let description = grown(&w);
    assert!(
        description.to_string().ends_with(" to 1050"),
        "{description}"
    );

    common::open(&w, SAMPLE_45);
    let description = grown(&w);
    assert!(
        description.to_string().ends_with(" to 1050"),
        "{description}"
    );
}

#[test]
fn an_initializer_a_save_system_names_reads_as_its_file_writes_it() {
    let w = webview();
    let opened = common::open(&w, SAMPLE);
    let named = opened
        .galaxy
        .systems
        .iter()
        .find(|s| !s.initializer.is_empty())
        .expect("a system the save names an initializer for");
    let err = invoke::<InitializerDefinition>(
        &w,
        "get_initializer_definition",
        json!({ "name": named.initializer }),
    )
    .expect_err("nothing to read without game data");
    assert_eq!(err.kind, ErrorKind::Op);

    let Some((w, _)) = common::with_game_data(SAMPLE) else {
        return;
    };
    let def: InitializerDefinition = invoke(
        &w,
        "get_initializer_definition",
        json!({ "name": named.initializer }),
    )
    .expect("the definition");
    assert_eq!(def.name, named.initializer);
    assert!(def.text.starts_with(&named.initializer), "{}", def.text);
    assert!(def.at.line > 0);
    assert_eq!(
        kind(invoke::<InitializerDefinition>(
            &w,
            "get_initializer_definition",
            json!({ "name": "no_such_initializer" }),
        )),
        ErrorKind::NotFound
    );
}

/// `issues.sav` lists Gidzerak (789) in a nebula it lies outside. Its key `Gidzerak` reads as
/// written until game data loads, and then as the install localises it.
#[test]
fn issues_read_again_name_a_system_as_the_install_loaded_after_the_open_does() {
    const ISSUES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/issues.sav");
    let dir = tempfile::tempdir().expect("temp dir");
    let install = common::hand_written(
        dir.path(),
        &[
            ("common/defines/00_defines.txt", ""),
            (
                "localisation/english/names_l_english.yml",
                "l_english:\n Gidzerak:0 \"Gidzer'ak\"\n",
            ),
        ],
    );
    let membership = |w: &_| {
        let issues: Vec<Issue> = invoke(w, "get_issues", json!({})).expect("the issues");
        let found: Vec<String> = issues
            .into_iter()
            .filter(|i| i.code == IssueCode::NebulaMembership && i.systems == [789])
            .map(|i| i.message.to_string())
            .collect();
        assert_eq!(found.len(), 1, "{found:?}");
        found[0].clone()
    };

    let w = common::opened(ISSUES);
    let before = membership(&w);
    assert!(before.starts_with("System 789 (Gidzerak) "), "{before}");
    invoke::<Value>(
        &w,
        "load_game_data",
        json!({ "installPath": install, "mods": false }),
    )
    .unwrap_or_else(|e| panic!("load game data: {}", e.message));
    let after = membership(&w);
    assert!(after.starts_with("System 789 (Gidzer'ak) "), "{after}");
}

/// A chosen user folder is where the playset comes from, and the summary says so.
#[test]
fn game_data_loads_the_playset_of_the_chosen_user_folder() {
    let w = webview();
    let (_dir, install, user) = common::user_folder_tree();
    let summary: GameDataSummary = invoke(
        &w,
        "load_game_data",
        json!({
            "installPath": install.to_string_lossy(),
            "userDir": user.to_string_lossy(),
        }),
    )
    .unwrap_or_else(|e| panic!("load game data: {}", e.message));
    let mods: Vec<&str> = summary.mods.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(mods, ["chosen_mod"]);
    assert_eq!(
        summary.user_dir,
        Some(UserDir {
            path: user,
            source: UserDirSource::Chosen,
        })
    );
}

/// Before game data loads, Paint a Galaxy is looked for in the chosen user folder, else in
/// the one the given install's launcher settings name.
#[test]
fn paint_a_galaxy_is_found_in_the_chosen_or_named_user_folder() {
    let w = webview();
    let (_dir, install, user) = common::user_folder_tree();
    std::fs::create_dir_all(user.join("mod/paint")).expect("mod tree");
    std::fs::write(
        user.join("mod/paint.mod"),
        "name=\"Paint a Galaxy\"\npath=\"mod/paint\"\n",
    )
    .expect("descriptor");
    common::launcher_points_at(&install, &user);
    let scenarios = user.join("mod/paint/map/setup_scenarios");

    for args in [
        json!({ "userDir": user.to_string_lossy() }),
        json!({ "installPath": install.to_string_lossy() }),
    ] {
        let paint: Option<PaintModView> =
            invoke(&w, "paint_mod", args.clone()).expect("the launcher's files");
        let paint = paint.unwrap_or_else(|| panic!("{args}: no Paint a Galaxy"));
        assert_eq!(
            paint.scenarios_dir.as_deref().map(std::path::Path::new),
            Some(scenarios.as_path()),
            "{args}"
        );
        assert!(!paint.enabled, "{args}: the playset leaves it out");
    }
}
