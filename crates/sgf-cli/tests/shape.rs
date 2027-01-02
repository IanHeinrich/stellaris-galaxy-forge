//! `sgf shape`.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use sgf_core::{archive, shape};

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
        "country/#/budget/current_month/balance/planet_buildings_temples",
        "a budget line named for what pays or earns, there when an empire has it; no budget is read",
    ),
    (
        "country/#/budget/current_month/balance/planet_farmers/minerals",
        "a budget line named for what pays or earns, there when an empire has it; no budget is read",
    ),
    (
        "country/#/budget/current_month/balance/planet_miners/energy",
        "a budget line named for what pays or earns, there when an empire has it; no budget is read",
    ),
    (
        "country/#/budget/current_month/balance/planet_pops_traits",
        "a budget line named for what pays or earns, there when an empire has it; no budget is read",
    ),
    (
        "country/#/budget/current_month/expenses/planet_buildings_temples",
        "a budget line named for what pays or earns, there when an empire has it; no budget is read",
    ),
    (
        "country/#/budget/current_month/expenses/planet_miners/energy",
        "a budget line named for what pays or earns, there when an empire has it; no budget is read",
    ),
    (
        "country/#/budget/current_month/expenses/planet_pops_traits",
        "a budget line named for what pays or earns, there when an empire has it; no budget is read",
    ),
    (
        "country/#/budget/current_month/income/planet_farmers/minerals",
        "a budget line named for what pays or earns, there when an empire has it; no budget is read",
    ),
    (
        "country/#/budget/current_month/income/planet_pops_traits",
        "a budget line named for what pays or earns, there when an empire has it; no budget is read",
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
        "country/#/intel/[]/hostile/[]/coordinate/randomized",
        "`no` on where an empire saw hostile forces, and sightings aren't read",
    ),
    (
        "country/#/modules/standard_grand_archive_module/exhibits/historical_item",
        "the ids of an empire's exhibits of one kind",
    ),
    (
        "country/#/modules/standard_grand_archive_module/exhibits/xeno_geology",
        "the ids of an empire's exhibits of one kind",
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
        "fleet/#/current_order/aggressive_stance_fleet_order/return_coordinate/coordinate/randomized",
        "`no` on the point a fleet returns to, which isn't read",
    ),
    (
        "galaxy/ideologies_enabled",
        "a game setup switch that the galaxy settings don't offer",
    ),
    (
        "message/coordinate",
        "where a notification on screen points",
    ),
    (
        "message/date",
        "a notification's day, which SetDate moves as any date",
    ),
    (
        "message/end",
        "the day a notification leaves the screen, which SetDate moves as any date",
    ),
    ("message/localization", "the key of a notification's text"),
    ("message/message_type", "`none` on the one notification"),
    ("message/notification", "a number on the one notification"),
    ("message/receiver", "the empire a notification is for"),
    ("message/type", "the kind of a notification"),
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
        "a number per colour name, where 4.5 lists `used_color` names; what it counts isn't \
         known, as the numbers add to 56 in a sample with 45 countries",
    ),
    (
        "zone_slots/#/zone_slot",
        "the kind of a slot, such as `slot_city_01`; the zone standing in it is what is read",
    ),
    ("zones/#/killed", "marks a removed zone"),
];

const KEY_PATHS: &str = include_str!("../../sgf-core/src/keys/paths.rs");

/// Whether `keys/paths.rs` has a row for `path` itself, `*` standing for any name. An entry of
/// a table, `#` or `[]`, is no key, so a row through it will do. No new path stands in a block
/// that is read as a whole.
fn is_read(path: &str) -> bool {
    let entry = path.ends_with("/#") || path.ends_with("/[]");
    KEY_PATHS
        .lines()
        .filter_map(|line| line.trim().strip_prefix('"')?.split_once("\" => "))
        .any(|(row, _)| {
            let mut row = row.split('/');
            path.split('/')
                .all(|part| row.next().is_some_and(|word| word == part || word == "*"))
                && (entry || row.next().is_none())
        })
}

/// The version the name of a sample save starts with: `4.6` of `4.6.2-2300`.
fn sample_version(name: &str) -> Option<(u32, u32)> {
    let mut numbers = name.split('-').next()?.split('.');
    let major = numbers.next()?.parse().ok()?;
    Some((major, numbers.next()?.parse().ok()?))
}

#[test]
fn a_sample_is_placed_by_the_first_two_numbers_of_its_name() {
    assert_eq!(sample_version("4.6-day-one"), Some((4, 6)));
    assert_eq!(sample_version("4.6.2-2300"), Some((4, 6)));
    assert_eq!(sample_version("4.10.1-2250"), Some((4, 10)));
    assert_eq!(sample_version("3.4"), Some((3, 4)));
}

/// The first-day and early sample saves of 4.0 and later with their versions. `issues.sav` is
/// left out as it holds what no game wrote, and a late game as what it adds comes with its
/// age more than its version.
fn samples() -> Vec<((u32, u32), PathBuf)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata");
    std::fs::read_dir(dir)
        .expect("testdata reads")
        .filter_map(|entry| {
            let path = entry.expect("a directory entry").path();
            let name = path.file_name()?.to_str()?.strip_suffix(".sav")?;
            if name == "issues" || name.ends_with("-late") {
                return None;
            }
            let version = sample_version(name)
                .unwrap_or_else(|| panic!("no version starts the name of {name}.sav"));
            (version >= (4, 0)).then_some((version, path))
        })
        .collect()
}

/// Every key path the saves hold.
fn paths_of<'a>(saves: impl Iterator<Item = &'a PathBuf>) -> BTreeMap<String, usize> {
    saves
        .flat_map(|path| {
            let save = archive::read_sav(path).expect("a sample reads");
            shape::key_paths(&save.gamestate).expect("its shape")
        })
        .collect()
}

#[test]
fn each_path_new_in_the_newest_sample_is_read_or_has_a_reason_not_to_be() {
    let samples = samples();
    let newest = samples.iter().map(|(version, _)| *version).max();
    let of = |new: bool| {
        paths_of(
            samples
                .iter()
                .filter(move |(version, _)| (Some(*version) == newest) == new)
                .map(|(_, path)| path),
        )
    };
    let added = shape::diff(&of(false), &of(true)).added;
    let unread: BTreeSet<&str> = added
        .iter()
        .map(String::as_str)
        .filter(|path| !is_read(path))
        .collect();
    // A new block nothing reads covers what is new in it.
    let highest: BTreeSet<&str> = unread
        .iter()
        .copied()
        .filter(|path| {
            !path
                .match_indices('/')
                .any(|(at, _)| unread.contains(&path[..at]))
        })
        .collect();
    let listed: BTreeSet<&str> = UNREAD.iter().map(|(path, _)| *path).collect();
    assert_eq!(highest, listed);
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
fn dates_says_when_the_first_day_is_the_only_one_to_find() {
    let out = sgf(&["shape", "--dates", "--section", "galaxy", SAMPLE_4_6]);
    ok(&out);
    assert_eq!(
        stdout(&out),
        "numbers that read as a day or an hour from 2200.01.01 to 2200.01.01\n\
         the save is on the first day of the game, so only that day is looked for: \
         a later save says more\n\
         not moved by SetDate:\n  none\n\
         moved by SetDate:\n  none\n"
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
