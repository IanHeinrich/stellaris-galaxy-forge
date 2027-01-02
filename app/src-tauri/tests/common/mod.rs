//! Scaffolding shared by the IPC command test binaries, on the real sample save.
#![allow(dead_code)]

use std::sync::{Arc, LazyLock};

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sgf_app_lib::state::game_data::GameDataState;
use sgf_core::views::{ErrorKind, OpenResult, SgfError};
use sgf_gamedata::{GameData, LoadOptions};
use tauri::ipc::{CallbackFn, InvokeBody, InvokeResponseBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{App, Builder, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.4-early.sav");
/// The Stellaris 3.4 sample, whose saves take none of the whole-entry ops.
pub const SAMPLE_34: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/3.4.sav");
/// The Stellaris 4.5 sample, whose galaxy was set up at 2x resource abundance and whose
/// pool holds 46 unused nebula names.
pub const SAMPLE_45: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/4.5-day-one.sav"
);
/// The Stellaris 4.6 sample, a save that deletes systems it already had.
pub const SAMPLE_46: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/4.6-day-one.sav"
);
/// A late game of Stellaris 4.6.2, with truces and subjects.
pub const SAMPLE_46_LATE: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.6-late.sav");
/// A late game of Stellaris 4.5, with a war.
pub const SAMPLE_45_LATE: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.5-late.sav");
pub const SCENARIO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/scenario_grammar.txt"
);
pub const PAINTED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/paint_a_galaxy.txt"
);

/// Build the app from `builder`. On macOS a program can use `generate_context!` only once.
pub fn build(builder: Builder<MockRuntime>) -> App<MockRuntime> {
    builder
        .build(tauri::generate_context!())
        .expect("build app")
}

pub fn webview() -> WebviewWindow<MockRuntime> {
    let app = build(sgf_app_lib::configure(mock_builder()));
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("build webview")
}

pub fn invoke<T: DeserializeOwned>(
    webview: &WebviewWindow<MockRuntime>,
    cmd: &str,
    args: Value,
) -> Result<T, SgfError> {
    match invoke_raw(webview, cmd, args) {
        Ok(body) => Ok(body.deserialize().expect("deserialise response")),
        Err(v) => Err(serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{e}: {v}"))),
    }
}

/// Open the document at `path` as the session; the test fails if it does not open.
pub fn open(webview: &WebviewWindow<MockRuntime>, path: impl Serialize) -> OpenResult {
    let path = json!(path);
    invoke(webview, "open_document", json!({ "path": path }))
        .unwrap_or_else(|e| panic!("open {path}: {}", e.message))
}

/// A fresh app with the document at `path` open.
pub fn opened(path: impl Serialize) -> WebviewWindow<MockRuntime> {
    let webview = webview();
    open(&webview, path);
    webview
}

/// The install's game data without mods, which may shadow what a test reads, loaded once
/// per binary; `None` without an install.
pub static GAME_DATA: LazyLock<Option<Arc<GameData>>> = LazyLock::new(|| {
    have_install().then(|| {
        let opts = LoadOptions {
            mods: false,
            ..LoadOptions::default()
        };
        Arc::new(sgf_gamedata::load(&opts, sgf_gamedata::Meter::silent()).expect("load game data"))
    })
});

/// A fresh app holding the install's game data, with the document at `path` open; `None`
/// without an install.
pub fn with_game_data(path: impl Serialize) -> Option<(WebviewWindow<MockRuntime>, OpenResult)> {
    let webview = game_data_webview()?;
    let opened = open(&webview, path);
    Some((webview, opened))
}

/// A fresh app holding the install's game data, with nothing open; `None` without an install.
pub fn game_data_webview() -> Option<WebviewWindow<MockRuntime>> {
    let game_data = GAME_DATA.as_ref()?;
    let webview = webview();
    webview
        .app_handle()
        .state::<GameDataState>()
        .store(Some(Arc::clone(game_data)));
    Some(webview)
}

/// The command's response as the IPC layer hands it back, from the webview's own
/// origin on this platform; an error is whatever the layer or the command rejected
/// with, which for a refused argument is a plain string rather than an `SgfError`.
pub fn invoke_raw(
    webview: &WebviewWindow<MockRuntime>,
    cmd: &str,
    args: Value,
) -> Result<InvokeResponseBody, Value> {
    let url = if cfg!(any(windows, target_os = "android")) {
        "http://tauri.localhost"
    } else {
        "tauri://localhost"
    };
    let request = InvokeRequest {
        cmd: cmd.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: url.parse().unwrap(),
        body: InvokeBody::Json(args),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    get_ipc_response(webview, request)
}

/// An install of `files`, each a path under the install and its text, written under `dir`
/// with an empty English localisation; returns its root.
pub fn hand_written(dir: &std::path::Path, files: &[(&str, &str)]) -> std::path::PathBuf {
    let install = dir.join("install");
    let stub = [("localisation/english/fx_l_english.yml", "l_english:\n")];
    for (rel, text) in stub.iter().chain(files) {
        let file = install.join(rel);
        std::fs::create_dir_all(file.parent().expect("a directory")).expect("the install tree");
        std::fs::write(file, text).expect("an install file");
    }
    install
}

/// An install whose yard removes its planet's moons as its frame finishes and spawns a ring
/// round the planet as it is finished.
pub const YARD: &str = "fx_yard_0 = {
	on_build_complete = { fromfrom.planet = { every_moon = { remove_planet = yes } } }
}
fx_yard_1 = {
	upgrade_from = { fx_yard_0 }
	on_build_complete = {
		spawn_planet = {
			class = pc_fx_ring
			location = fromfrom.planet
			orbit_location = yes
			orbit_distance_offset = 0.00001
			size = 12
			init_effect = { set_name = \"Processing Ring\" }
		}
	}
}
";

/// A fresh app with the 4.5 sample open and the install of [`YARD`], written under `dir`, as
/// its game data.
pub fn with_yard(dir: &std::path::Path) -> WebviewWindow<MockRuntime> {
    let install = hand_written(dir, &[("common/megastructures/fx.txt", YARD)]);
    let w = opened(SAMPLE_45);
    invoke::<Value>(
        &w,
        "load_game_data",
        json!({ "installPath": install, "mods": false }),
    )
    .unwrap_or_else(|e| panic!("load game data: {}", e.message));
    w
}

/// The `rawVersion` of the install the tests read, so an assertion on the version
/// survives a game update.
pub fn install_version() -> Option<String> {
    let install = sgf_gamedata::install::discovery::find_install(None).ok()?;
    sgf_gamedata::install::discovery::install_version(&install)
}

/// Whether this machine has a Stellaris install. Without one the tests that
/// need it return green, which is what happens on CI; `SGF_REQUIRE_INSTALL`
/// turns that skip into a failure.
pub fn have_install() -> bool {
    if sgf_gamedata::install::discovery::find_install(None).is_ok() {
        return true;
    }
    let required = std::env::var_os("SGF_REQUIRE_INSTALL").is_some_and(|v| !v.is_empty());
    assert!(
        !required,
        "SGF_REQUIRE_INSTALL is set and no Stellaris install was found: \
         the tests that read one would have asserted nothing",
    );
    eprintln!("skipped: no Stellaris install");
    false
}

pub fn kind<T: std::fmt::Debug>(r: Result<T, SgfError>) -> ErrorKind {
    r.expect_err("expected an error").kind
}

/// A minimal install and a user folder beside it, under one temporary directory: the user
/// folder's playset enables the one mod `chosen_mod`, and its `save games/empire_1` holds a
/// copy of [`SAMPLE`]. Returns the directory, the install and the user folder.
pub fn user_folder_tree() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = tempfile::tempdir().expect("tempdir");
    let install = dir.path().join("install");
    std::fs::create_dir_all(install.join("common")).expect("install tree");
    std::fs::create_dir_all(install.join("localisation/english")).expect("install tree");
    std::fs::write(
        install.join("localisation/english/fx_l_english.yml"),
        "l_english:\n",
    )
    .expect("localisation stub");
    let user = dir.path().join("user");
    std::fs::create_dir_all(user.join("mod/chosen_mod")).expect("mod tree");
    std::fs::write(
        user.join("mod/chosen_mod.mod"),
        "name=\"chosen_mod\"\npath=\"mod/chosen_mod\"\n",
    )
    .expect("descriptor");
    std::fs::write(
        user.join("dlc_load.json"),
        r#"{"disabled_dlcs":[],"enabled_mods":["mod/chosen_mod.mod"]}"#,
    )
    .expect("dlc_load.json");
    let campaign = user.join("save games/empire_1");
    std::fs::create_dir_all(&campaign).expect("campaign folder");
    std::fs::copy(SAMPLE, campaign.join("2206.11.16.sav")).expect("copy sample");
    (dir, install, user)
}

/// Point the launcher settings of `install` at the user folder `user` through `gameDataPath`.
pub fn launcher_points_at(install: &std::path::Path, user: &std::path::Path) {
    let settings = json!({ "gameDataPath": user.to_string_lossy() });
    std::fs::write(install.join("launcher-settings.json"), settings.to_string())
        .expect("launcher-settings.json");
}
