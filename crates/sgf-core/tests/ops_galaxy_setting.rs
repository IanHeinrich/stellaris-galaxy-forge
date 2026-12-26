//! The galaxy setting op on the sample saves: the diff of an edit of each kind of setting is
//! snapshotted, a reload of the edited bytes and the app's delta read the new value, and
//! undo puts the original bytes back.

use sgf_core::archive::GalaxySettings;
use sgf_core::ops::{GalaxySetting, Op, OpError};
use sgf_core::session::{OpResult, Session};

use crate::common;
use common::diff::{plain_report, snapshot_step};
use common::edit::replace_once;
use common::{assert_refusals, current, open, open_3_4, open_4_6, open_edited, reprojected, text};

fn set(setting: GalaxySetting) -> Op {
    Op::SetGalaxySetting { setting }
}

fn settings(session: &Session) -> GalaxySettings {
    let settings = session.graph().settings.clone();
    settings.expect("a save's settings")
}

/// The projection, a reload of the bytes and the app's delta agree on the settings.
fn assert_read(session: &Session, result: &OpResult, label: &str) {
    let now = session.graph().settings.clone();
    assert_eq!(reprojected(session).settings, now, "{label}: reload");
    let edit = session.edit_result(result.clone());
    assert_eq!(edit.delta.settings, now, "{label}: reaches the app");
}

/// The gamestate's lines `after` has and `before` lacks, and the other way round.
fn changed_lines<'a>(before: &'a str, after: &'a str) -> Vec<(&'a str, &'a str)> {
    assert_eq!(before.lines().count(), after.lines().count());
    before
        .lines()
        .zip(after.lines())
        .filter(|(old, new)| old != new)
        .collect()
}

#[test]
fn each_kind_of_setting_changes_one_line_of_the_4_6_sample() {
    for (snapshot, setting, description) in [
        (
            "setting_difficulty",
            GalaxySetting::Difficulty("grand_admiral".to_owned()),
            "Set difficulty to grand admiral",
        ),
        (
            "setting_crisis_type",
            GalaxySetting::CrisisType("contingency".to_owned()),
            "Set crisis type to contingency",
        ),
        (
            "setting_crisis_strength",
            GalaxySetting::CrisisStrength(0.25),
            "Set crisis strength to 0.25",
        ),
        (
            "setting_victory_year",
            GalaxySetting::VictoryYear(1),
            "Set victory year to 2201",
        ),
        (
            "setting_ai_modifiers",
            GalaxySetting::DifficultyAdjustedAiModifiers(true),
            "Set difficulty-adjusted AI modifiers to yes",
        ),
        (
            "setting_storm_cap",
            GalaxySetting::CosmicStormMidGameSpawnMaxCap(400),
            "Set mid-game cosmic storm cap to 400",
        ),
    ] {
        let mut session = open_4_6();
        let result = snapshot_step(&mut session, snapshot, set(setting));
        assert_eq!(result.entry.description.to_string(), description);
        assert_read(&session, &result, snapshot);
        assert_eq!(
            changed_lines(&text(&open_4_6()), &text(&session)).len(),
            1,
            "{snapshot}"
        );
    }
}

/// Every setting written with a value of its own is read back from its own key.
#[test]
fn every_setting_is_read_back_from_the_key_it_writes() {
    let word = || "sgf_word".to_owned();
    let mut session = open_4_6();
    for setting in [
        GalaxySetting::Difficulty(word()),
        GalaxySetting::DifficultyAdjustedAiModifiers(true),
        GalaxySetting::Scaling(word()),
        GalaxySetting::Aggressiveness(word()),
        GalaxySetting::CrisisType(word()),
        GalaxySetting::CrisisStrength(7.25),
        GalaxySetting::MidGameStart(701),
        GalaxySetting::EndGameStart(702),
        GalaxySetting::VictoryYear(703),
        GalaxySetting::CosmicStormEarlyGameSpawnChanceScale(7.5),
        GalaxySetting::CosmicStormMidGameSpawnChanceScale(7.75),
        GalaxySetting::CosmicStormLateGameSpawnChanceScale(8.25),
        GalaxySetting::CosmicStormEarlyGameSpawnMaxCap(704),
        GalaxySetting::CosmicStormMidGameSpawnMaxCap(705),
        GalaxySetting::CosmicStormLateGameSpawnMaxCap(706),
        GalaxySetting::CosmicStormSpawnCooldownScale(8.5),
        GalaxySetting::CosmicStormDevastation(8.75),
        GalaxySetting::VoidwormsScaling(9.25),
        GalaxySetting::CutholoidsScaling(9.5),
        GalaxySetting::FallenEmpireStrengthScale(9.75),
        GalaxySetting::Technology(10.25),
        GalaxySetting::Traditions(10.5),
        GalaxySetting::TechnologyDifficultyScale(word()),
        GalaxySetting::NavalCapacityMult(10.75),
        GalaxySetting::CommandLimitGalaxyMult(11.25),
        GalaxySetting::LogisticCeiling(11.5),
        GalaxySetting::LogisticCeilingV2(11.75),
        GalaxySetting::GrowthScale(12.25),
        GalaxySetting::LogisticsFleetUpkeepCosts(12.5),
        GalaxySetting::LogisticsPlanetDeficitCosts(12.75),
        GalaxySetting::IdeologyReachScaling(13.25),
    ] {
        let written = serde_json::to_value(&setting).expect("serialise the setting");
        let key = written["key"]
            .as_str()
            .expect("the setting's key")
            .to_owned();
        session
            .apply(set(setting))
            .unwrap_or_else(|e| panic!("{key}: {e}"));
        let read = serde_json::to_value(settings(&session)).expect("serialise the settings");
        assert_eq!(read[&key], written["value"], "{key}");
    }
    assert_eq!(reprojected(&session).settings, session.graph().settings);
}

#[test]
fn a_4_4_edit_leaves_the_ship_designs_beside_the_settings_as_they_were() {
    let mut session = open();
    let before = text(&session);
    assert!(before.contains("\n\tdesign=\n"));
    let result = session
        .apply(set(GalaxySetting::Difficulty("cadet".to_owned())))
        .expect("apply");
    assert_eq!(
        changed_lines(&before, &text(&session)),
        [("\tdifficulty=commodore", "\tdifficulty=cadet")]
    );
    assert_read(&session, &result, "4.4");
    common::snapshot("setting_difficulty_4_4", &plain_report(&session, &result));
}

#[test]
fn a_3_4_edit_writes_the_keys_3_4_holds() {
    let mut session = open_3_4();
    let before = text(&session);
    for setting in [
        GalaxySetting::Scaling("yes".to_owned()),
        GalaxySetting::LogisticCeiling(2.0),
    ] {
        session.apply(set(setting)).expect("apply");
    }
    assert_eq!(
        changed_lines(&before, &text(&session)),
        [
            ("\tscaling=no", "\tscaling=yes"),
            ("\tlogistic_ceiling=1.5", "\tlogistic_ceiling=2"),
        ]
    );
    session.undo().expect("undo").expect("an edit to undo");
    session.undo().expect("undo").expect("an edit to undo");
    assert_eq!(current(&session), session.doc().original());
}

#[test]
fn a_key_the_save_lacks_is_added_last_and_its_undo_takes_it_out() {
    let mut session = open();
    assert_eq!(settings(&session).ideology_reach_scaling, None);
    let result = snapshot_step(
        &mut session,
        "setting_added_key",
        set(GalaxySetting::IdeologyReachScaling(0.5)),
    );
    assert_read(&session, &result, "added");
    assert_eq!(settings(&session).ideology_reach_scaling, Some(0.5));
}

#[test]
fn undo_writes_the_old_text_back_as_it_stood() {
    for old in ["crises=4.00000", "crises=\"4\"", "crises=four"] {
        let mut session = common::open_edited(|gamestate| {
            replace_once(gamestate, "\tcrises=5\n", &format!("\t{old}\n"));
        });
        session
            .apply(set(GalaxySetting::CrisisStrength(2.0)))
            .expect("apply");
        session.undo().expect("undo").expect("the setting");
        assert_eq!(current(&session), session.doc().original(), "{old}");
    }
}

#[test]
fn a_setting_is_refused_where_it_changes_nothing_or_would_break_the_file() {
    assert_refusals(
        &mut open_4_6(),
        [
            (
                set(GalaxySetting::Difficulty("commodore".to_owned())),
                "The difficulty is already commodore.",
            ),
            (
                set(GalaxySetting::DifficultyAdjustedAiModifiers(false)),
                "The difficulty-adjusted AI modifiers is already no.",
            ),
            (
                set(GalaxySetting::CrisisStrength(4.0)),
                "The crisis strength is already 4.",
            ),
            (
                set(GalaxySetting::VictoryYear(300)),
                "The victory year is already 2500.",
            ),
            (
                set(GalaxySetting::CrisisType("con\"tingency".to_owned())),
                "Can't use \"con\\\"tingency\" as a galaxy setting. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
            ),
            (
                set(GalaxySetting::Scaling(String::new())),
                "Nothing was entered for a galaxy setting.",
            ),
        ],
    );
    let mut padded = open_edited(|gamestate| {
        replace_once(gamestate, "\tcrises=5\n", "\tcrises=5.00\n");
    });
    assert!(matches!(
        padded.apply(set(GalaxySetting::CrisisStrength(5.0))),
        Err(OpError::Unchanged(_))
    ));
    assert!(matches!(
        padded.apply(set(GalaxySetting::CrisisStrength(f64::NAN))),
        Err(OpError::NotFinite)
    ));
    assert!(!padded.doc().is_dirty());
}
