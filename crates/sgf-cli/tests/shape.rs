//! `sgf shape`.
use std::collections::BTreeSet;

use crate::common::{SAMPLE, SAMPLE_4_5, SAMPLE_4_6, broken, ok, sgf, stdout};

#[test]
fn shape_diff_lists_the_keys_one_game_version_added_and_dropped() {
    let out = sgf(&[
        "shape",
        "--diff",
        SAMPLE,
        SAMPLE_4_5,
        "--section",
        "country,galactic_object,galaxy",
    ]);
    ok(&out);
    let text = stdout(&out);
    assert!(
        text.contains(
            "
+ country/#/flag/use_map_color
"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "
+ galactic_object/#/arm
"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "
- galaxy/design
"
        ),
        "{text}"
    );
    assert!(
        text.ends_with(
            "
3 sections differ
"
        ),
        "{text}"
    );
    assert!(
        !text.contains(
            "
planets
"
        ),
        "{text}"
    );
}

/// The paths the newest sample has and no older one does, that nothing in the editor reads, and
/// why. A path the editor reads is listed in `keys/paths.rs` instead.
const UNREAD: &[(&str, &str)] = &[
    (
        "ambient_object/#/killed",
        "marks the row kept for a removed ambient object",
    ),
    (
        "buildings/#/killed",
        "marks the row kept for a removed building",
    ),
    (
        "camera_focus",
        "what the camera was on when the game was saved",
    ),
    (
        "clusters/[]/position/randomized",
        "`no` on a cluster's centre, and only a cluster's systems are read",
    ),
    (
        "colony/#/num_pops",
        "a colony's pop count; `num_sapient_pops` is the one read",
    ),
    (
        "colony/#/num_potential_followers",
        "the game's count of a colony's pops an ideology could win",
    ),
    (
        "country/#/ai_platform_armor_ratio_override",
        "how one empire's AI armours its defence platforms",
    ),
    (
        "country/#/ai_platform_shields_ratio_override",
        "how one empire's AI shields its defence platforms",
    ),
    (
        "country/#/ai_platform_weapon_preference_override",
        "the weapons one empire's AI puts on defence platforms",
    ),
    (
        "country/#/flag/background/scenario",
        "`no` on every flag, and a flag edit leaves it as it is",
    ),
    (
        "country/#/flag/icon/scenario",
        "`no` on every flag, and a flag edit leaves it as it is",
    ),
    (
        "country/#/modules/standard_ideology_module",
        "an empty block on two empires",
    ),
    (
        "country/#/num_potential_followers",
        "the game's count of an empire's pops an ideology could win",
    ),
    (
        "districts/#/killed",
        "marks a removed district, which no colony lists",
    ),
    (
        "exhibits/#/activated",
        "`yes` on a museum exhibit that is on show",
    ),
    (
        "exhibits/#/specimen/exhibition_date",
        "the day an exhibit went on show, which SetDate moves as any date",
    ),
    (
        "galaxy/ideologies_enabled",
        "a game setup switch that the galaxy settings don't offer",
    ),
    (
        "num_potential_followers",
        "the game's count of the galaxy's pops an ideology could win",
    ),
    (
        "num_sapient_pops",
        "the game's count of the galaxy's sapient pops",
    ),
    (
        "pop_groups/#/can_follow_ideology",
        "a flag on a pop group, and pops are not edited",
    ),
    (
        "pop_groups/#/killed",
        "marks the row kept for a removed pop group",
    ),
    (
        "ships/#/original_owner",
        "the empire one ship first belonged to",
    ),
    (
        "starbase_mgr/starbases/#/update_flag",
        "a number on two starbases that the game keeps for itself",
    ),
    ("tenets", "a new table, empty on the first day"),
    (
        "used_border_color",
        "the game's count of empires by border colour, in place of `used_color`",
    ),
    ("zones/#/killed", "marks a removed zone"),
];

const KEY_PATHS: &str = include_str!("../../sgf-core/src/keys/paths.rs");

/// Whether `keys/paths.rs` has a row at `path` or under it, `*` standing for any name.
fn is_read(path: &str) -> bool {
    KEY_PATHS
        .lines()
        .filter_map(|line| line.trim().strip_prefix('"')?.split_once("\" => "))
        .any(|(row, _)| {
            let mut row = row.split('/');
            path.split('/')
                .all(|part| row.next().is_some_and(|word| word == part || word == "*"))
        })
}

/// The sample saves of 4.0 and later with the version their name starts with, `issues.sav`
/// left out as it holds what no game wrote.
fn samples() -> Vec<((u32, u32), String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata");
    std::fs::read_dir(dir)
        .expect("testdata reads")
        .filter_map(|entry| {
            let path = entry.expect("a directory entry").path();
            let name = path.file_name()?.to_str()?.strip_suffix(".sav")?;
            let (major, minor) = name.split('-').next()?.split_once('.')?;
            let version = (major.parse().ok()?, minor.parse().ok()?);
            (version >= (4, 0)).then(|| (version, path.to_string_lossy().into_owned()))
        })
        .collect()
}

#[test]
fn each_path_new_in_the_newest_sample_is_read_or_has_a_reason_not_to_be() {
    let samples = samples();
    let newest = samples.iter().map(|(version, _)| *version).max();
    let (new, old): (Vec<_>, Vec<_>) = samples
        .iter()
        .partition(|(version, _)| Some(*version) == newest);
    let mut unread = BTreeSet::new();
    for (_, sample) in new {
        let mut args = vec!["shape", sample.as_str()];
        for (_, older) in &old {
            args.extend(["--diff", older.as_str()]);
        }
        let out = sgf(&args);
        ok(&out);
        unread.extend(
            stdout(&out)
                .lines()
                .filter_map(|line| line.strip_prefix("+ "))
                .filter(|path| !is_read(path))
                .map(str::to_owned),
        );
    }
    let listed: BTreeSet<String> = UNREAD.iter().map(|(path, _)| (*path).to_owned()).collect();
    assert_eq!(unread, listed);
}

#[test]
fn a_diff_lists_only_the_highest_path_of_what_is_new_or_gone() {
    let copy = broken(&[(
        "galaxy",
        "template=\"medium\"",
        "template=\"medium\"\n\tzz_new={\n\t\tzz_inner={ a=1 }\n\t}",
    )]);
    let diff = |args: &[&str]| {
        let out = sgf(&[&["shape", "--section", "galaxy"], args].concat());
        ok(&out);
        stdout(&out)
    };
    assert_eq!(
        diff(&["--diff", SAMPLE_4_5, copy.path()]),
        "galaxy\n+ galaxy/zz_new\n\n1 section differs\n"
    );
    assert_eq!(
        diff(&["--diff", copy.path(), SAMPLE_4_5]),
        "galaxy\n- galaxy/zz_new\n\n1 section differs\n"
    );
}

#[test]
fn a_diff_with_several_saves_adds_what_none_has_and_removes_what_all_have() {
    let out = sgf(&[
        "shape",
        "--section",
        "galaxy",
        "--diff",
        SAMPLE,
        "--diff",
        SAMPLE_4_5,
        SAMPLE_4_6,
    ]);
    ok(&out);
    assert_eq!(
        stdout(&out),
        "galaxy\n+ galaxy/ideologies_enabled\n+ galaxy/ideology_reach_scaling\n\n\
         1 section differs\n"
    );
}

#[test]
fn dates_lists_day_and_hour_counts_and_which_the_date_change_moves() {
    // The 4.5 sample is at 2201.03.25: day 792444 and hour 62818656 to 62818679.
    let copy = broken(&[(
        "galaxy",
        "template=\"medium\"",
        "template=\"medium\"\n\tzz_day=792444\n\tzz_later=792445\n\tzz_early=791999\n\t\
         zz_hour=62808000\n\tzz_list={ 792000 62818679 62818680 }\n\t\
         flags={ zz=62808000 zz_timed={ flag_days=792000 } }",
    )]);
    let out = sgf(&["shape", "--dates", "--section", "galaxy", copy.path()]);
    ok(&out);
    assert_eq!(
        stdout(&out),
        "numbers that read as a day or an hour from 2200.01.01 to 2201.03.25\n\
         not moved by SetDate:\n\
         \x20       1 days  galaxy/flags/*/flag_days\n\
         \x20       1 days  galaxy/zz_day\n\
         \x20       1 days  galaxy/zz_list\n\
         \x20       1 hours galaxy/zz_hour\n\
         \x20       1 hours galaxy/zz_list\n\
         moved by SetDate:\n\
         \x20       1 hours galaxy/flags/*\n"
    );
}
