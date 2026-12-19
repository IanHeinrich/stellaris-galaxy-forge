//! Which user folder a load reads its playset from: the one the player chose, the one the
//! install's `launcher-settings.json` names in `gameDataPath`, or the default, and what the
//! load says when that folder holds no playset or `gameDataPath` cannot be followed.

use crate::common;

use std::fs;
use std::path::{Path, PathBuf};

use sgf_core::library::{IgnoredGameDataPath, UserDir, UserDirSource};
use sgf_gamedata::install::discovery;
use sgf_gamedata::views::GameDataSummary;
use sgf_gamedata::{Diagnostic, GameData};

/// An install under `root` whose launcher settings give `game_data_path`.
fn install_pointing_at(root: &Path, game_data_path: &str) -> PathBuf {
    let install = root.join("install");
    fs::create_dir_all(install.join("common")).expect("the install tree");
    fs::create_dir_all(install.join("localisation/english")).expect("the install tree");
    fs::write(
        install.join("localisation/english/fx_l_english.yml"),
        "l_english:\n",
    )
    .expect("the localisation stub");
    let settings = serde_json::json!({ "rawVersion": "v4.5.2", "gameDataPath": game_data_path });
    fs::write(install.join("launcher-settings.json"), settings.to_string())
        .expect("launcher-settings.json");
    install
}

/// A user folder under `root` whose playset enables the one mod `name`.
fn user_folder(root: &Path, folder: &str, name: &str) -> PathBuf {
    let dir = root.join(folder);
    common::playset(&dir, &[(name, &[])]);
    dir
}

fn mod_names(gd: &GameData) -> Vec<&str> {
    gd.mods.iter().map(|m| m.name.as_str()).collect()
}

fn user_dir_of(gd: &GameData) -> Option<UserDir> {
    let summary = GameDataSummary::from(gd);
    assert_eq!(
        summary.user_dir, gd.layout.user_dir,
        "the summary says so too"
    );
    summary.user_dir
}

/// The user-folder diagnostics a load raised.
fn user_dir_diagnostics(gd: &GameData) -> Vec<&Diagnostic> {
    gd.diagnostics
        .iter()
        .filter(|d| matches!(d.kind(), "no_playset" | "game_data_path_ignored"))
        .collect()
}

#[test]
fn a_game_data_path_that_names_a_folder_is_where_the_playset_is_read() {
    let dir = tempfile::tempdir().expect("temp dir");
    let moved = user_folder(dir.path(), "moved", "moved_mod");
    let install = install_pointing_at(dir.path(), &moved.to_string_lossy());

    let gd = common::load_tree(&install, None, true);
    assert_eq!(mod_names(&gd), ["moved_mod"]);
    assert_eq!(
        user_dir_of(&gd),
        Some(UserDir {
            path: moved,
            source: UserDirSource::LauncherSettings,
        })
    );
    assert_eq!(user_dir_diagnostics(&gd), Vec::<&Diagnostic>::new());
}

#[test]
fn a_chosen_folder_beats_the_launchers() {
    let dir = tempfile::tempdir().expect("temp dir");
    let moved = user_folder(dir.path(), "moved", "moved_mod");
    let chosen = user_folder(dir.path(), "chosen", "chosen_mod");
    let install = install_pointing_at(dir.path(), &moved.to_string_lossy());

    let gd = common::load_tree(&install, Some(&chosen), true);
    assert_eq!(mod_names(&gd), ["chosen_mod"]);
    assert_eq!(
        user_dir_of(&gd),
        Some(UserDir {
            path: chosen,
            source: UserDirSource::Chosen,
        })
    );
    assert_eq!(user_dir_diagnostics(&gd), Vec::<&Diagnostic>::new());
}

/// Mods stay off, so the default folder this machine has is named but not read.
#[test]
fn a_game_data_path_that_cannot_be_followed_falls_back_to_the_default_and_says_so() {
    let dir = tempfile::tempdir().expect("temp dir");
    let gone = dir.path().join("gone");
    for (value, ignored) in [
        (
            "%STEAM_ROOT%/Stellaris".to_owned(),
            IgnoredGameDataPath::UnknownToken {
                value: "%STEAM_ROOT%/Stellaris".to_owned(),
            },
        ),
        (
            gone.to_string_lossy().into_owned(),
            IgnoredGameDataPath::Missing {
                value: gone.to_string_lossy().into_owned(),
                path: gone.clone(),
            },
        ),
    ] {
        let install = install_pointing_at(dir.path(), &value);
        let gd = common::load_tree(&install, None, false);
        assert_eq!(
            user_dir_of(&gd).map(|d| d.source),
            Some(UserDirSource::Default),
            "{value}"
        );
        assert_eq!(
            user_dir_diagnostics(&gd),
            [&Diagnostic::GameDataPathIgnored {
                file: install.join("launcher-settings.json"),
                ignored,
            }]
        );
    }
}

#[test]
fn a_user_folder_without_a_playset_says_so() {
    let dir = tempfile::tempdir().expect("temp dir");
    let empty = dir.path().join("empty");
    fs::create_dir_all(&empty).expect("an empty folder");
    let install = install_pointing_at(dir.path(), "%USER_DOCUMENTS%/Paradox Interactive/Stellaris");

    for chosen in [empty, dir.path().join("missing")] {
        let gd = common::load_tree(&install, Some(&chosen), true);
        assert_eq!(
            user_dir_diagnostics(&gd),
            [&Diagnostic::NoPlayset {
                dir: chosen.clone()
            }]
        );
        let summary = GameDataSummary::from(&gd);
        let view = summary
            .diagnostics
            .iter()
            .find(|d| d.kind == "no_playset")
            .expect("the summary lists it");
        assert!(
            view.message
                .to_string()
                .starts_with("No playset or mods found in "),
            "{}",
            view.message
        );
        assert!(mod_names(&gd).is_empty());
    }

    let gd = common::load_tree(&install, Some(&dir.path().join("missing")), false);
    assert_eq!(
        user_dir_diagnostics(&gd),
        Vec::<&Diagnostic>::new(),
        "only a load with mods looks for a playset"
    );
}

fn settings_in(root: &Path, text: &str) -> PathBuf {
    let dir = root.join("user");
    fs::create_dir_all(&dir).expect("the user folder");
    fs::write(dir.join("settings.txt"), text).expect("settings.txt");
    dir
}

fn language_of(user_dir: &Path) -> Option<String> {
    discovery::stellaris_language(Some(user_dir), None)
}

#[test]
fn the_language_is_the_folder_name_behind_the_settings_language_line() {
    let dir = tempfile::tempdir().expect("temp dir");
    let user = settings_in(
        dir.path(),
        "force_pow2_textures=no\nlanguage=\"l_russian\"\ngraphics=\n{\n\tsize=\n\t{\n\t\tx=1920\n\t}\n}\n",
    );
    assert_eq!(language_of(&user).as_deref(), Some("russian"));

    let user = settings_in(
        dir.path(),
        "language = \"l_simp_chinese\"\r\nmusic_volume=0.5\r\n",
    );
    assert_eq!(language_of(&user).as_deref(), Some("simp_chinese"));

    let user = settings_in(dir.path(), "language=l_english\n");
    assert_eq!(language_of(&user).as_deref(), Some("english"));
}

#[test]
fn a_nested_or_malformed_language_line_is_no_language() {
    let dir = tempfile::tempdir().expect("temp dir");
    for text in [
        "music_volume=0.5\n",
        "graphics=\n{\n\tlanguage=\"l_russian\"\n}\n",
        "language=\"russian\"\n",
        "language=\"l_\"\n",
        "language=\n",
        "",
    ] {
        let user = settings_in(dir.path(), text);
        assert_eq!(language_of(&user), None, "{text:?}");
    }
}

#[test]
fn a_user_folder_without_settings_has_no_language() {
    let dir = tempfile::tempdir().expect("temp dir");
    assert_eq!(language_of(dir.path()), None);
}

#[test]
fn the_language_is_read_where_the_launcher_settings_put_the_user_folder() {
    let dir = tempfile::tempdir().expect("temp dir");
    let moved = settings_in(dir.path(), "language=\"l_polish\"\n");
    let install = install_pointing_at(dir.path(), &moved.to_string_lossy());
    assert_eq!(
        discovery::stellaris_language(None, Some(&install)).as_deref(),
        Some("polish")
    );
}

const PDX_SETTINGS: &str = "\"graphics\"=\n{\n\t\"language\"=\n\t{\n\t\tvalue=\"l_french\"\n\t\tversion=0\n\t}\n}\n\"System\"=\n{\n\t\"language\"=\n\t{\n\t\tvalue=\"l_german\"\n\t\tversion=0\n\t}\n}\n";

#[test]
fn pdx_settings_holds_the_language_in_a_system_block() {
    let dir = tempfile::tempdir().expect("temp dir");
    let user = dir.path().join("user");
    fs::create_dir_all(&user).expect("the user folder");
    fs::write(user.join("pdx_settings.txt"), PDX_SETTINGS).expect("pdx_settings.txt");
    assert_eq!(language_of(&user).as_deref(), Some("german"));
}

#[test]
fn pdx_settings_wins_over_settings() {
    let dir = tempfile::tempdir().expect("temp dir");
    let user = settings_in(dir.path(), "language=\"l_russian\"\n");
    fs::write(user.join("pdx_settings.txt"), PDX_SETTINGS).expect("pdx_settings.txt");
    assert_eq!(language_of(&user).as_deref(), Some("german"));
}

#[test]
fn a_language_just_picked_in_the_launcher_wins_over_the_games_last_one() {
    let dir = tempfile::tempdir().expect("temp dir");
    let user = settings_in(dir.path(), "language=\"l_english\"\n");
    // The launcher opens a block on the key's line and ends the file without a newline.
    fs::write(
        user.join("pdx_settings.txt"),
        "\"Graphics\"={\n\t\"vsync\"={\n\t\tenabled=yes\n\t\tversion=0\n\t}\n}\n\"System\"={\n\t\"language\"={\n\t\tvalue=\"l_spanish\"\n\t\tversion=0\n\t}\n}",
    )
    .expect("pdx_settings.txt");
    assert_eq!(language_of(&user).as_deref(), Some("spanish"));
}

#[test]
fn settings_answers_when_pdx_settings_names_no_language() {
    let dir = tempfile::tempdir().expect("temp dir");
    let user = settings_in(dir.path(), "language=\"l_russian\"\n");
    fs::write(
        user.join("pdx_settings.txt"),
        "\"System\"=\n{\n\t\"fullscreen\"=\n\t{\n\t\tvalue=yes\n\t\tversion=0\n\t}\n}\n",
    )
    .expect("pdx_settings.txt");
    assert_eq!(language_of(&user).as_deref(), Some("russian"));
}

#[test]
fn a_byte_order_mark_does_not_hide_the_language() {
    let dir = tempfile::tempdir().expect("temp dir");
    let user = settings_in(dir.path(), "\u{feff}language=\"l_polish\"\n");
    assert_eq!(language_of(&user).as_deref(), Some("polish"));
    fs::write(
        user.join("pdx_settings.txt"),
        ["\u{feff}", PDX_SETTINGS].concat(),
    )
    .expect("pdx_settings.txt");
    assert_eq!(language_of(&user).as_deref(), Some("german"));
}
