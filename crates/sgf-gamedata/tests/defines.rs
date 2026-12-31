//! The game's defines: the last value a file gives, and a word about each one no file gives.

use sgf_gamedata::Diagnostic;

use crate::common;

fn missing(gd: &sgf_gamedata::GameData) -> Vec<String> {
    let mut keys = gd.diagnostics.iter().filter_map(|d| match d {
        Diagnostic::DefinesMissing { keys } => Some(keys.clone()),
        _ => None,
    });
    let found = keys.next().unwrap_or_default();
    assert_eq!(keys.next(), None);
    found
}

#[test]
fn the_installed_game_gives_every_define_that_is_read() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    assert_eq!(missing(gd), Vec::<String>::new());
    let picks = gd.leaders.leader_picks;
    assert_eq!((picks.top_level, picks.first_traits), (10, 1));
    assert_eq!(gd.bodies.dig_site_days, 90);
}

#[test]
fn a_define_no_file_gives_or_that_is_no_number_is_named() {
    let (_dir, gd) = common::hand_written(&[(
        "common/defines/00_defines.txt",
        "NGameplay = { LEADER_MAX_SKILL_CAP = ten ETHOS_MAX_POINTS = 5 }\n",
    )]);
    assert_eq!(gd.empires.ethic_points, 5);
    assert_eq!(gd.leaders.leader_picks.top_level, 10);
    let missing = missing(&gd);
    let named = |key: &str| missing.iter().any(|missing| missing == key);
    assert!(named("NGameplay.LEADER_MAX_SKILL_CAP"), "{missing:?}");
    assert!(named("NGraphics.MOON_SCALE"), "{missing:?}");
    assert!(!named("NGameplay.ETHOS_MAX_POINTS"), "{missing:?}");
}

#[test]
fn a_mods_defines_replace_the_games() {
    let (_dir, gd) = common::hand_written_with_mods(
        &[(
            "common/defines/00_defines.txt",
            "NGameplay = {
	LEADER_MAX_SKILL_CAP = 10
	LEADER_TRAIT_SELECTION_LEVELS = { 1 2 3 }
	ARCHAEOLOGICAL_SITE_DISCOVERY_DAYS = 90
}\n",
        )],
        &[(
            "Longer Lives",
            &[(
                "common/defines/zz_lives.txt",
                "NGameplay = {
	LEADER_MAX_SKILL_CAP = 15
	LEADER_TRAIT_SELECTION_LEVELS = { 1 1 4 }
	ARCHAEOLOGICAL_SITE_DISCOVERY_DAYS = 30
}\n",
            )],
        )],
    );
    let picks = gd.leaders.leader_picks;
    assert_eq!((picks.top_level, picks.first_traits), (15, 2));
    assert_eq!(gd.bodies.dig_site_days, 30);
}
