//! The anomaly ops on both 4.x samples: the diff an add and a removal produce is
//! snapshotted, the planet page reads the anomaly and its finders back, and undo puts
//! the original bytes back.

use sgf_core::entity::PlanetPageAnomaly;
use sgf_core::entity::get_planet_page;
use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common;
use common::diff::{round_trip, snapshot_step};
use common::{current, open, open_4_5};

const ASTEROID: &str = "asteroid_uninhabitable_category";
const PLAYER: u32 = 0;

fn add(planet: u32, category: &str) -> Op {
    Op::AddAnomaly {
        body: planet,
        category: category.to_owned(),
    }
}

fn remove(planet: u32) -> Op {
    Op::RemoveAnomaly { body: planet }
}

/// The anomaly planet `id`'s page shows.
fn anomaly(session: &Session, id: u32) -> Option<PlanetPageAnomaly> {
    get_planet_page(session.doc(), id)
        .unwrap_or_else(|e| panic!("planet {id}: {e}"))
        .anomaly
}

fn waiting(category: &str, found_by: &[u32]) -> Option<PlanetPageAnomaly> {
    Some(PlanetPageAnomaly {
        category: category.to_owned(),
        found_by: found_by.to_vec(),
    })
}

#[test]
fn a_planet_no_one_has_surveyed_takes_the_key_alone() {
    // 4.5: Olbers' barren 585; 4.4: 749, which only country 17 has surveyed.
    for (mut session, planet, name, named) in [
        (open_4_5(), 585, "unsurveyed_4_5", "Xu Nur I #585"),
        (open(), 749, "unsurveyed_4_4", "Grugmora I #749"),
    ] {
        assert_eq!(anomaly(&session, planet), None);
        let result = snapshot_step(&mut session, name, add(planet, ASTEROID));
        assert_eq!(
            result.entry.description.to_string(),
            format!("Added anomaly {ASTEROID} to {named}")
        );
        assert_eq!(anomaly(&session, planet), waiting(ASTEROID, &[]));
        assert_eq!(result.details_stale.len(), 1, "the planet's system");
    }
}

#[test]
fn a_planet_the_player_has_surveyed_is_listed_for_the_player() {
    // Planet 3 of the 4.5 home system, surveyed at the start, is in the player's
    // `surveyed_deposit_holders` but names no `surveyed_by`; the player's `events` is empty.
    // Planet 1 of the 4.4 home system is the same.
    for (mut session, planet, name, named) in [
        (open_4_5(), 3, "surveyed_4_5", "planet #3"),
        (open(), 1, "surveyed_4_4", "Mercury #1"),
    ] {
        let result = snapshot_step(&mut session, name, add(planet, ASTEROID));
        assert_eq!(
            result.entry.description.to_string(),
            format!("Added anomaly {ASTEROID} to {named}, found by empire 0")
        );
        assert_eq!(anomaly(&session, planet), waiting(ASTEROID, &[PLAYER]));

        session.apply(remove(planet)).expect("remove it");
        assert_eq!(current(&session), session.doc().original(), "{name}");
    }
}

#[test]
fn a_removal_takes_the_key_and_the_planet_from_every_finder() {
    let mut session = open_4_5();
    let found = anomaly(&session, 185).expect("planet 185's anomaly");
    assert_eq!(found.found_by, [16_777_221]);
    let result = snapshot_step(&mut session, "remove_4_5", remove(185));
    assert_eq!(
        result.entry.description.to_string(),
        "Removed anomaly AIANOM_RESEARCHDEPO_CAT from Epsilon Cygni V a #185"
    );
    assert_eq!(anomaly(&session, 185), None);
    assert_eq!(
        anomaly(&session, 182).expect("182's").found_by,
        [16_777_221],
        "the other planet stays listed"
    );
    session.undo().expect("undo").expect("a step");
    assert_eq!(anomaly(&session, 185), Some(found));
}

/// The finders are read again from a country's row after each edit, undo and redo of it, once
/// a move of the date has rewritten every row.
#[test]
fn the_finders_follow_each_rewrite_of_a_country() {
    let mut session = open_4_5();
    let finders = |session: &Session| {
        [185, 182].map(|id| anomaly(session, id).map(|anomaly| anomaly.found_by))
    };
    let (both, one, again) = (
        [Some(vec![16_777_221]), Some(vec![16_777_221])],
        [None, Some(vec![16_777_221])],
        [Some(Vec::new()), Some(vec![16_777_221])],
    );
    let date = "2301.03.25".parse().expect("a date");
    session.apply(Op::SetDate { date }).expect("the date");
    assert_eq!(finders(&session), both);
    session.apply(remove(185)).expect("remove");
    assert_eq!(finders(&session), one);
    session
        .apply(add(185, "AIANOM_RESEARCHDEPO_CAT"))
        .expect("add it again");
    assert_eq!(finders(&session), again);
    for expected in [&one, &both, &both] {
        session.undo().expect("undo").expect("a step");
        assert_eq!(finders(&session), *expected);
    }
    for expected in [&both, &one, &again] {
        session.redo().expect("redo").expect("a step");
        assert_eq!(finders(&session), *expected);
    }
}

#[test]
fn a_removal_undone_lists_the_planet_for_its_finders_again() {
    // 7807 is the only planet country 16777220 lists, so its list goes and comes back; 2090 is
    // last of two in country 51's; 2600 no country has found; the red dwarf 1895, a star, is
    // the only planet country 16777218 lists, before its situations.
    for (session, planet) in [
        (open(), 7807),
        (open(), 2090),
        (open_4_5(), 2600),
        (open_4_5(), 1895),
    ] {
        let mut session = session;
        let before = anomaly(&session, planet).expect("an anomaly");
        session.apply(remove(planet)).expect("remove");
        assert_eq!(anomaly(&session, planet), None);
        session.undo().expect("undo").expect("a step");
        assert_eq!(anomaly(&session, planet), Some(before));
        assert_eq!(
            current(&session),
            session.doc().original(),
            "planet {planet}"
        );
    }
    let mut session = open();
    snapshot_step(&mut session, "remove_only_entry_4_4", remove(7807));
}

#[test]
fn an_anomaly_round_trips_from_the_file_as_opened() {
    round_trip(open(), remove(2090));
    round_trip(open(), add(749, ASTEROID));
}

#[test]
fn a_star_takes_an_anomaly_as_any_body_does() {
    // 584 is its system's star; the game places the Distant Stars star anomalies on stars.
    let mut session = open_4_5();
    snapshot_step(&mut session, "star_4_5", add(584, "DISTAR_TIME_CAT"));
    assert_eq!(anomaly(&session, 584), waiting("DISTAR_TIME_CAT", &[]));
}

#[test]
fn an_anomaly_is_refused_for_a_held_one_none_or_a_bad_category() {
    let mut session = open_4_5();
    let refusals = [
        (add(99_999, ASTEROID), "Planet #99999 doesn't exist."),
        (
            add(185, ASTEROID),
            "There's already an anomaly on Epsilon Cygni V a #185 (AIANOM_RESEARCHDEPO_CAT). Remove it to add another.",
        ),
        (remove(585), "There's no anomaly on Xu Nur I #585."),
        (add(585, ""), "Nothing was entered for an anomaly category."),
        (
            add(585, "two words"),
            "Can't use \"two words\" as an anomaly category. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
        ),
    ];
    common::assert_refusals(&mut session, refusals);
}
