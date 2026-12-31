//! What the defines say the setup screen's sliders run between, from the install and from a mod
//! that overrides them, by the key a save writes each setting under, and the words the other
//! settings take against the names the install gives them.

use std::collections::{BTreeMap, BTreeSet};

use crate::common;

use sgf_core::archive::GalaxySettings;
use sgf_core::format::save::SETTING_WORDS;
use sgf_gamedata::SettingRange;
use sgf_gamedata::views::GameDataSummary;

#[test]
fn setting_ranges_come_from_the_defines_a_mod_overrides() {
    assert_eq!(
        *common::cached_fixture().galaxy.setting_ranges,
        BTreeMap::new(),
        "the fixture install gives none"
    );

    let dir = tempfile::tempdir().expect("temp dir");
    let install = dir.path().join("install");
    let user = dir.path().join("user");
    let defines = install.join("common/defines/00_defines.txt");
    std::fs::create_dir_all(defines.parent().expect("a directory")).expect("the install tree");
    std::fs::write(
        &defines,
        "NGameplay = {\n\tVICTORY_YEAR_MIN = 100\n\tVICTORY_YEAR_MAX = 1050\n\
         \tTECH_COST_MIN = 0.25\n\tMID_GAME_START_MAX = 400\n\tMID_GAME_START_MIN = 25\n}\n",
    )
    .expect("the defines");
    let stub = install.join("localisation/english/fx_l_english.yml");
    std::fs::create_dir_all(stub.parent().expect("a directory")).expect("the install tree");
    std::fs::write(stub, "l_english:\n").expect("the localisation stub");
    common::playset(
        &user,
        &[(
            "ranges",
            &[(
                "common/defines/zz_ranges.txt",
                "NGameplay = {\n\tMID_GAME_START_MAX = 900\n}\n",
            )],
        )],
    );
    let gd = common::load_tree(&install, Some(&user), true);
    let range = |min, max| SettingRange { min, max };
    assert_eq!(
        GameDataSummary::from(&gd).setting_ranges,
        BTreeMap::from([
            ("mid_game_start".to_owned(), range(25.0, 900.0)),
            ("victory_year".to_owned(), range(100.0, 1050.0)),
        ])
    );
}

#[test]
fn the_install_gives_a_range_to_every_setting_with_a_slider_but_the_crisis_strength() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    assert_eq!(gd.galaxy.setting_ranges.len(), 23);
    let settings = serde_json::to_value(GalaxySettings::default()).expect("the settings' keys");
    for (key, range) in gd.galaxy.setting_ranges.iter() {
        assert!(settings.get(key).is_some(), "{key} is a setting of a save");
        assert!(range.min < range.max, "{key}: {range:?}");
    }
    assert!(!gd.galaxy.setting_ranges.contains_key("crises"));
}

/// The localisation keys of the install's English files, as each line starts.
fn install_keys(install: &std::path::Path) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let mut dirs = vec![install.join("localisation/english")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).expect("the localisation").flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let bytes = std::fs::read(path).expect("a localisation file");
            keys.extend(
                String::from_utf8_lossy(&bytes)
                    .lines()
                    .filter_map(|line| Some(line.trim_start().split_once(':')?.0.to_owned())),
            );
        }
    }
    keys
}

/// What the install names with `prefix`, less the explanations beside the names. A choice of
/// `described` has one of its own, which tells it from the older names left in the files.
fn choices(keys: &BTreeSet<String>, prefix: &str, described: Option<&str>) -> BTreeSet<String> {
    keys.iter()
        .filter_map(|key| key.strip_prefix(prefix))
        .filter(|rest| {
            let explains = ["_DESC", "_TOOLTIP"].iter().any(|end| rest.ends_with(end));
            let explained = |with| keys.contains(&format!("{prefix}{rest}{with}"));
            !explains && *rest != "LABEL" && described.is_none_or(explained)
        })
        .map(str::to_lowercase)
        .collect()
}

#[test]
fn the_words_of_each_setting_are_the_ones_the_install_names() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let keys = install_keys(&gd.layout.install);
    for (setting, words) in SETTING_WORDS {
        let (prefix, described, before) = match *setting {
            "difficulty" => ("DIFFICULTY_", Some("_DESC"), ""),
            "scaling" => ("SCALING_", Some("_DESC"), "scaling_"),
            "aggressiveness" => ("AGGRESSIVENESS_", None, ""),
            "crisis_type" => ("CRISIS_TYPE_", None, ""),
            "technology_difficulty_scale" => ("DIFF_TECH_SCALING_", None, "scaling_"),
            other => panic!("{other} has no names to check"),
        };
        let named: BTreeSet<String> = choices(&keys, prefix, described)
            .into_iter()
            .map(|word| format!("{before}{word}"))
            .collect();
        let offered: BTreeSet<String> = words.iter().map(|word| (*word).to_owned()).collect();
        assert_eq!(offered, named, "{setting}");
    }
}
