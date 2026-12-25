//! `AddFlag` and `RemoveFlag` on the sample saves, at each level that holds flags: the
//! diff each writes is snapshotted, the projections read the flags back with their values,
//! undo puts the bytes back, and the inverse of a removal writes back the value it took.

use sgf_core::entity::get_planet_page;
use sgf_core::ops::{FlagHolder, Op, OpError, PlanetFlag};
use sgf_core::session::Session;
use sgf_core::views::{Capabilities, Flag, FlagLevels, FlagValue};

use crate::common;
use common::diff::{round_trip, snapshot_step, step_report};
use common::edit::{open_4_5_edited, replace_once};
use common::{
    assert_refusals, country, current, free_spots, open_4_5, open_4_6, planets, reopened,
};

/// Day one, the date of every flag galaxy generation sets in both samples.
const DAY_ONE: u32 = 62_808_000;
/// The 4.5 sample's date, 2201.03.25, which a flag added there is dated.
const TODAY_4_5: u32 = 62_818_656;
/// A 4.5 planet without a `flags` block, which takes a modifier.
const BARREN: u32 = 585;
/// The 4.5 planet whose one flag is the timer `3_year_owner_change_flag`.
const TIMED_PLANET: u32 = 2;
/// The 4.6 country without a `flags` block.
const UNFLAGGED_COUNTRY: u32 = 5;

fn add(holder: FlagHolder, name: &str) -> Op {
    Op::AddFlag {
        holder,
        name: name.to_owned(),
        value: None,
    }
}

fn remove(holder: FlagHolder, name: &str) -> Op {
    Op::RemoveFlag {
        holder,
        name: name.to_owned(),
    }
}

fn system(system: u32) -> FlagHolder {
    FlagHolder::System { system }
}

fn body(body: u32) -> FlagHolder {
    FlagHolder::Body { body }
}

fn empire(country: u32) -> FlagHolder {
    FlagHolder::Country { country }
}

fn plain(date: u32) -> FlagValue {
    FlagValue::Plain { date }
}

/// The flags `holder` holds as the session's projections read them.
fn flags(session: &Session, holder: FlagHolder) -> Vec<Flag> {
    match holder {
        FlagHolder::Galaxy => session.graph().global_flags.clone(),
        FlagHolder::System { system } => session.system(system).expect("a system").flags.clone(),
        FlagHolder::Body { body } => {
            let page = get_planet_page(session.doc(), body).expect("a planet");
            let system = page.system.expect("a system");
            let planet = planets(session, system).into_iter().find(|p| p.id == body);
            planet.expect("the planet").flags
        }
        FlagHolder::Country { country: id } => {
            country(&session.graph().countries, id).flags.clone()
        }
    }
}

fn value(session: &Session, holder: FlagHolder, name: &str) -> Option<FlagValue> {
    let flags = flags(session, holder);
    flags.into_iter().find(|f| f.name == name).map(|f| f.value)
}

/// Round-trip and snapshot `op`, which adds or removes the flag `name` on `holder`, and
/// check the projection reads `after` for it; then remove it or add it again, which reads
/// `before` again. Returns the description.
#[track_caller]
fn step(mut session: Session, snapshot: &str, op: Op, after: Option<FlagValue>) -> String {
    let (Op::AddFlag { holder, name, .. } | Op::RemoveFlag { holder, name }) = op.clone() else {
        unreachable!("a flag op")
    };
    let before = value(&session, holder, &name);
    let back = match before.clone() {
        Some(value) => Op::AddFlag {
            holder,
            name: name.clone(),
            value: Some(value),
        },
        None => remove(holder, &name),
    };
    let result = snapshot_step(&mut session, snapshot, op);
    assert_eq!(value(&session, holder, &name), after, "{snapshot}");
    assert_eq!(
        value(&reopened(&mut session), holder, &name),
        after,
        "{snapshot}"
    );
    session.apply(back).expect("taken back");
    assert_eq!(
        value(&session, holder, &name),
        before,
        "{snapshot}: taken back"
    );
    result.entry.description.to_string()
}

#[test]
fn a_flag_is_added_and_removed_at_each_level_of_the_4_5_sample() {
    let today = Some(plain(TODAY_4_5));
    let added = [
        (FlagHolder::Galaxy, "sgf_switch", "galaxy_add_4_5"),
        (system(1), "precursor_3", "system_add_4_5"),
        (body(BARREN), "sgf_marker", "body_add_4_5"),
        (empire(0), "sgf_story", "country_add_4_5"),
    ];
    let mut descriptions = Vec::new();
    for (holder, name, snapshot) in added {
        descriptions.push(step(open_4_5(), snapshot, add(holder, name), today.clone()));
    }
    let removed = [
        (
            FlagHolder::Galaxy,
            "gray_goo_crisis_set",
            "galaxy_remove_4_5",
        ),
        (system(0), "precursor_3", "system_remove_4_5"),
        (
            body(TIMED_PLANET),
            "3_year_owner_change_flag",
            "body_remove_4_5",
        ),
        (empire(0), "energy_storage_1000", "country_remove_4_5"),
    ];
    for (holder, name, snapshot) in removed {
        descriptions.push(step(open_4_5(), snapshot, remove(holder, name), None));
    }
    common::snapshot("descriptions_4_5", &descriptions.join("\n"));
}

#[test]
fn a_flag_is_added_and_removed_at_each_level_of_the_4_6_sample() {
    let today = Some(plain(DAY_ONE));
    let added = [
        (FlagHolder::Galaxy, "sgf_switch", "galaxy_add_4_6"),
        (system(0), "precursor_3", "system_add_4_6"),
        (body(7), "sgf_marker", "body_add_4_6"),
        (empire(UNFLAGGED_COUNTRY), "sgf_story", "country_add_4_6"),
    ];
    for (holder, name, snapshot) in added {
        step(open_4_6(), snapshot, add(holder, name), today.clone());
    }
    let removed = [
        (
            FlagHolder::Galaxy,
            "asteroid_sighted_pre_ftl_global",
            "galaxy_remove_4_6",
        ),
        (system(2), "marauder_system", "system_remove_4_6"),
        (body(3), "3_year_owner_change_flag", "body_remove_4_6"),
        (
            empire(0),
            "was_recently_targeted_by_voidworms",
            "country_remove_4_6",
        ),
    ];
    for (holder, name, snapshot) in removed {
        step(open_4_6(), snapshot, remove(holder, name), None);
    }
}

#[test]
fn the_projections_read_each_flag_with_its_date_or_timer() {
    let session = open_4_5();
    assert_eq!(
        value(&session, system(0), "precursor_3"),
        Some(plain(DAY_ONE))
    );
    assert_eq!(
        value(&session, body(TIMED_PLANET), "3_year_owner_change_flag"),
        Some(FlagValue::Timed {
            date: DAY_ONE,
            days: 636
        })
    );
    assert_eq!(
        value(&session, empire(0), "was_recently_targeted_by_voidworms"),
        Some(FlagValue::Timed {
            date: DAY_ONE,
            days: 12_156
        })
    );
    let names: Vec<String> = flags(&session, empire(0))
        .into_iter()
        .map(|f| f.name)
        .collect();
    assert_eq!(
        names.last().map(String::as_str),
        Some("energy_storage_1000")
    );
    assert!(flags(&session, body(BARREN)).is_empty());
}

#[test]
fn a_planet_s_only_flag_removed_and_added_with_its_timer_is_written_back_exactly() {
    let mut session = open_4_5();
    let opened = current(&session);
    let holder = body(TIMED_PLANET);
    let result = session
        .apply(remove(holder, "3_year_owner_change_flag"))
        .expect("remove the timer");
    assert_eq!(
        result.inverse,
        Op::AddFlag {
            holder,
            name: "3_year_owner_change_flag".to_owned(),
            value: Some(FlagValue::Timed {
                date: DAY_ONE,
                days: 636
            }),
        }
    );
    assert!(flags(&session, holder).is_empty());
    session
        .apply(Op::AddFlag {
            holder,
            name: "3_year_owner_change_flag".to_owned(),
            value: Some(FlagValue::Timed {
                date: DAY_ONE,
                days: 636,
            }),
        })
        .expect("add it again");
    assert_eq!(current(&session), opened);
}

#[test]
fn the_last_flag_removed_and_added_is_written_back_exactly() {
    let mut session = open_4_6();
    let opened = current(&session);
    let name = "ignore_ai_building_limitations";
    let held = value(&session, body(3), name);
    session
        .apply(remove(body(3), name))
        .expect("remove the timer");
    session
        .apply(Op::AddFlag {
            holder: body(3),
            name: name.to_owned(),
            value: held,
        })
        .expect("add it again");
    assert_eq!(current(&session), opened);
}

#[test]
fn each_op_undoes_to_the_bytes_and_galaxy_the_save_opened_with() {
    round_trip(open_4_5(), add(empire(0), "sgf_story"));
    round_trip(open_4_6(), remove(FlagHolder::Galaxy, "game_started"));
}

#[test]
fn an_edit_undone_saves_the_gamestate_it_opened_with() {
    let mut session = open_4_6();
    let opened = current(&session);
    session
        .apply(add(system(0), "precursor_3"))
        .expect("add the flag");
    session.undo().expect("undo").expect("an op to undo");
    assert_eq!(current(&reopened(&mut session)), opened);
}

#[test]
fn a_flag_already_held_or_not_held_and_a_name_that_is_not_one_key_are_refused() {
    let mut session = open_4_5();
    assert_refusals(
        &mut session,
        [
            (
                add(FlagHolder::Galaxy, "game_started"),
                "flag game_started is already on the galaxy",
            ),
            (
                add(body(TIMED_PLANET), "3_year_owner_change_flag"),
                "flag 3_year_owner_change_flag is already on Alari planet #2",
            ),
            (
                remove(empire(0), "sgf_absent"),
                "flag sgf_absent is not on Test Empire #0",
            ),
            (
                remove(body(BARREN), "sgf_absent"),
                "flag sgf_absent is not on Xu Nur I #585",
            ),
            (add(system(0), ""), "empty text for: a flag"),
            (
                add(system(0), "two words"),
                "\"two words\" cannot be written as a flag",
            ),
            (add(system(0), "a=b"), "\"a=b\" cannot be written as a flag"),
            (add(system(0), "{x}"), "\"{x}\" cannot be written as a flag"),
            (
                remove(system(0), "\"precursor_3\""),
                "\"\\\"precursor_3\\\"\" cannot be written as a flag",
            ),
        ],
    );
}

#[test]
fn removing_a_modifier_whose_flag_was_removed_by_hand_takes_the_modifier_alone() {
    let mut session = open_4_5();
    let marker = PlanetFlag {
        flag: "candidate_marker".to_owned(),
        date: None,
    };
    session
        .apply(Op::AddBodyModifier {
            body: BARREN,
            modifier: "terraforming_candidate".to_owned(),
            days: vec![-1],
            feature: None,
            flags: vec![marker.clone()],
        })
        .expect("add the modifier with its flag");
    session
        .apply(remove(body(BARREN), "candidate_marker"))
        .expect("remove the flag by hand");
    let result = session
        .apply(Op::RemoveBodyModifier {
            body: BARREN,
            modifier: "terraforming_candidate".to_owned(),
            feature: None,
            flags: vec![marker],
        })
        .expect("remove the modifier");
    let Op::AddBodyModifier { flags, .. } = result.inverse else {
        panic!("the inverse adds the modifier back");
    };
    assert!(flags.is_empty(), "{flags:?}");
    assert!(value(&session, body(BARREN), "candidate_marker").is_none());
}

/// System 0 of the 4.5 sample's last flag, before which a test writes its own lines.
const SYSTEM_0_LAST: &str = "\t\t\tresource_region_volatile_motes_rich=62808000\n";

/// The 4.5 sample with `lines` written last in system 0's `flags`.
fn with_system_0_lines(lines: &str) -> Session {
    open_4_5_edited(|text| {
        let anchor =
            format!("\t\t\tAI_system_1=62808000\n\t\t\tprecursor_3=62808000\n{SYSTEM_0_LAST}");
        replace_once(text, &anchor, &format!("{anchor}{lines}"));
    })
}

/// Remove every flag `holder` has, one op each.
fn remove_all(session: &mut Session, holder: FlagHolder) {
    for flag in flags(session, holder) {
        session
            .apply(remove(holder, &flag.name))
            .expect("remove a flag");
    }
}

#[test]
fn a_galaxy_with_no_flags_left_takes_one_inside_its_block() {
    let mut session = open_4_6();
    remove_all(&mut session, FlagHolder::Galaxy);
    let report = step_report(&mut session, add(FlagHolder::Galaxy, "sgf_switch"));
    common::snapshot("galaxy_add_to_emptied_4_6", &report);
    assert_eq!(
        value(&reopened(&mut session), FlagHolder::Galaxy, "sgf_switch"),
        Some(plain(DAY_ONE))
    );
}

#[test]
fn a_galaxy_flags_block_written_on_one_line_takes_the_flag_between_its_braces() {
    let mut session = open_4_5_edited(|text| {
        let start = text.find("\nflags=\n{\n").expect("the global flags") + 1;
        let end = start + text[start..].find("\n}\n").expect("its close") + 2;
        text.replace_range(start..end, "flags={ }");
    });
    assert!(flags(&session, FlagHolder::Galaxy).is_empty());
    let report = step_report(&mut session, add(FlagHolder::Galaxy, "sgf_switch"));
    common::snapshot("galaxy_add_to_one_line_4_5", &report);
    assert_eq!(
        value(&reopened(&mut session), FlagHolder::Galaxy, "sgf_switch"),
        Some(plain(TODAY_4_5))
    );
}

#[test]
fn a_system_with_no_flags_block_gets_one_before_its_initializer() {
    let mut session = open_4_6();
    remove_all(&mut session, system(2));
    let report = step_report(&mut session, add(system(2), "precursor_3"));
    common::snapshot("system_add_without_block_4_6", &report);
}

#[test]
fn a_timed_flag_added_again_is_written_last_in_its_block() {
    let mut session = open_4_6();
    let name = "was_recently_targeted_by_voidworms";
    let held = value(&session, empire(0), name);
    session
        .apply(remove(empire(0), name))
        .expect("remove the timer");
    let again = Op::AddFlag {
        holder: empire(0),
        name: name.to_owned(),
        value: held,
    };
    let report = step_report(&mut session, again);
    common::snapshot("country_timer_put_back_4_6", &report);
}

#[test]
fn a_name_listed_twice_loses_both_lines_and_its_inverse_writes_back_the_first() {
    let mut session = with_system_0_lines("\t\t\tprecursor_3=62818000\n");
    let report = step_report(&mut session, remove(system(0), "precursor_3"));
    common::snapshot("system_remove_listed_twice_4_5", &report);
    assert!(value(&session, system(0), "precursor_3").is_none());
}

#[test]
fn a_flag_of_another_shape_is_listed_removed_and_written_back_exactly() {
    let mut session = with_system_0_lines("\t\t\tfoo=yes\n");
    let opened = current(&session);
    let other = FlagValue::Other {
        text: "yes".to_owned(),
    };
    assert_eq!(value(&session, system(0), "foo"), Some(other.clone()));
    let result = session
        .apply(remove(system(0), "foo"))
        .expect("remove the flag");
    assert_eq!(
        result.inverse,
        Op::AddFlag {
            holder: system(0),
            name: "foo".to_owned(),
            value: Some(other.clone()),
        }
    );
    session
        .apply(Op::AddFlag {
            holder: system(0),
            name: "foo".to_owned(),
            value: Some(other),
        })
        .expect("add it again");
    assert_eq!(current(&session), opened);
    assert_refusals(
        &mut session,
        [(
            Op::AddFlag {
                holder: system(1),
                name: "foo".to_owned(),
                value: Some(FlagValue::Other {
                    text: "{ open".to_owned(),
                }),
            },
            "\"{ open\" cannot be written as a flag's value",
        )],
    );
}

#[test]
fn a_scenario_takes_no_flag_level_and_refuses_both_ops() {
    let mut session = common::examples::scenario();
    assert_eq!(Capabilities::of(session.doc()).flags, FlagLevels::default());
    for op in [
        add(FlagHolder::Galaxy, "sgf_switch"),
        remove(system(4), "guardian"),
    ] {
        let name = op.name();
        let error = session.apply(op).expect_err(name);
        assert!(
            matches!(&error, OpError::Unsupported { op, .. } if *op == name),
            "{error}"
        );
    }
}

#[test]
fn a_save_whose_game_started_flag_is_gone_still_dates_flags_to_day_one() {
    let mut session = open_4_5();
    session
        .apply(remove(FlagHolder::Galaxy, "game_started"))
        .expect("remove game_started");
    let at = free_spots(&session, 1, 20.0)[0];
    let mut spec = common::spec::small("Sgf Day One", at, Vec::new());
    spec.flags = vec!["sgf_day_one".to_owned()];
    let result = session
        .apply(Op::AddSystemFromSpec { spec })
        .expect("add a system with a flag");
    let id = result
        .touched
        .iter()
        .copied()
        .max()
        .expect("the new system");
    assert_eq!(
        value(&session, system(id), "sgf_day_one"),
        Some(plain(DAY_ONE))
    );
}
