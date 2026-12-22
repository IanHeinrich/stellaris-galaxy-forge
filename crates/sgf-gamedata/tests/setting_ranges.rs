//! What the defines say the setup screen's sliders run between, from the install and from a mod
//! that overrides them, by the key a save writes each setting under.

use std::collections::BTreeMap;

use crate::common;

use sgf_core::archive::GalaxySettings;
use sgf_gamedata::SettingRange;
use sgf_gamedata::views::GameDataSummary;

#[test]
fn setting_ranges_come_from_the_defines_a_mod_overrides() {
    assert_eq!(
        *common::cached_fixture().setting_ranges,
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
    assert_eq!(gd.setting_ranges.len(), 23);
    let settings = serde_json::to_value(GalaxySettings::default()).expect("the settings' keys");
    for (key, range) in gd.setting_ranges.iter() {
        assert!(settings.get(key).is_some(), "{key} is a setting of a save");
        assert!(range.min < range.max, "{key}: {range:?}");
    }
    assert!(!gd.setting_ranges.contains_key("crises"));
}
