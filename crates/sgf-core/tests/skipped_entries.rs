//! A save with one entry in it that can't be read: it opens, the entry is an issue, the file
//! keeps it as it is, and every system that has nothing to do with it shows as it did.

use std::sync::LazyLock;

use sgf_core::projections::galaxy::GalaxyGraph;
use sgf_core::session::Session;

use crate::common;
use common::damage::{NONSENSE, empty, rewrite, section, spoil};
use common::{holds, open_4_6, open_edited_sample};

/// The sample as it is, with its details built.
static WHOLE: LazyLock<std::sync::Mutex<Session>> =
    LazyLock::new(|| std::sync::Mutex::new(common::warm(open_4_6())));

/// The 4.6 sample as `damage` leaves it.
fn damaged(damage: impl FnOnce(&mut String)) -> (Session, Vec<u8>) {
    let mut bytes = Vec::new();
    let session = open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
        damage(gamestate);
        bytes = gamestate.clone().into_bytes();
    });
    (session, bytes)
}

/// The issues of what can't be read, each with its systems.
fn unread(session: &Session) -> Vec<String> {
    session
        .validate()
        .iter()
        .filter(|issue| issue.code.as_str() == "entry_skipped")
        .map(|issue| format!("{} {:?}", issue.message, issue.systems))
        .collect()
}

/// The systems of `graph` and their details that differ from the whole sample's.
fn differing(session: &Session) -> Vec<u32> {
    let whole = WHOLE.lock().unwrap_or_else(|e| e.into_inner());
    let details = [session, &whole].map(|s| s.details().expect("details"));
    let node = |graph: &GalaxyGraph, id: u32| graph.systems.get(&id).cloned();
    let mut ids: Vec<u32> = whole.graph().systems.keys().copied().collect();
    ids.sort_unstable();
    ids.retain(|&id| {
        details[0].raw(id) != details[1].raw(id)
            || node(session.graph(), id) != node(whole.graph(), id)
    });
    ids
}

/// How many systems show something other than they do in the whole sample.
enum Shown {
    These(&'static [u32]),
    Some(usize),
}

use Shown::{Some as Many, These};

/// The sample as `damage` leaves it opens and builds its details, holds every byte of the file,
/// has just the issues `said` for what can't be read, and no system shows less for it but
/// `shown`.
#[track_caller]
fn check(name: &str, damage: impl FnOnce(&mut String), said: &[&str], shown: Shown) {
    let (session, bytes) = damaged(damage);
    assert!(holds(&session, &bytes), "{name}: the file is as it was");
    let differing = differing(&session);
    assert_eq!(unread(&session), said, "{name}");
    match shown {
        These(systems) => assert_eq!(differing, systems, "{name}"),
        Many(count) => assert_eq!(differing.len(), count, "{name}"),
    }
}

/// `rewrite` in system 1, which lies beside systems 84, 100 and 121.
fn in_system_1(from: &'static str, with: &'static str) -> impl FnOnce(&mut String) {
    move |gamestate| rewrite(gamestate, "galactic_object", 1, from, with)
}

fn spoilt(section: &'static str, id: u32) -> impl FnOnce(&mut String) {
    move |gamestate| spoil(gamestate, section, id)
}

fn emptied(section: &'static str) -> impl FnOnce(&mut String) {
    move |gamestate| empty(gamestate, section)
}

/// Rename the first `coordinate` of the save's first nebula.
fn nebula_without_a_centre(gamestate: &mut String) {
    let nebula = section(gamestate, "nebula");
    let key = "coordinate=";
    let at = nebula.start + gamestate[nebula].find(key).expect("its centre");
    gamestate.replace_range(at..at + key.len(), "coordinates=");
}

#[test]
fn a_part_of_a_system_or_a_nebula_that_cant_be_read_hides_only_itself() {
    for (from, with, said) in [
        ("coordinate=", "coordinates=", "missing coordinate"),
        ("x=256.41", "x=far", "coordinate.x is not a number"),
        ("x=256.41", "x=nan", "coordinate.x is not a number"),
        ("length=", "size=", "hyperlane: missing length"),
        ("to=", "toward=", "hyperlane: missing to"),
    ] {
        let said = format!("part of system 1 can't be read: {said} [1]");
        check(with, in_system_1(from, with), &[&said], These(&[1]));
    }
    check(
        "a nebula's centre",
        nebula_without_a_centre,
        &["part of nebula Yothmore Shroud can't be read: missing coordinate [166, 182, 337]"],
        These(&[]),
    );
    check(
        "a belt",
        |gamestate| {
            let (from, with) = ("inner_radius=230", "inner_radius=wide");
            rewrite(gamestate, "galactic_object", 2, from, with);
        },
        &["part of system 2 can't be read: asteroid_belts: inner_radius is not a number [2]"],
        These(&[2]),
    );
}

#[test]
fn a_lane_whose_length_cant_be_read_stays_a_lane() {
    let (session, _) = damaged(in_system_1("length=", "size="));
    let system = &session.graph().systems[&1];
    let ends: Vec<u32> = system.lanes.iter().map(|lane| lane.to).collect();
    assert_eq!(ends, [121, 84, 100]);
}

#[test]
fn a_nebula_that_cant_be_read_keeps_its_place_in_the_numbering() {
    let names = |session: &Session| -> Vec<String> {
        let nebulae = &session.graph().nebulae;
        nebulae.iter().map(|n| n.name.key.clone()).collect()
    };
    let whole = names(&open_4_6());
    let (session, _) = damaged(|gamestate| {
        let first = section(gamestate, "nebula");
        let text = &gamestate[first.clone()];
        let open = first.start
            + text
                .find(
                    "	{
",
                )
                .expect("its centre")
            + 3;
        gamestate.insert_str(open, NONSENSE);
    });
    let mut left = names(&session);
    assert_eq!(left[0], "");
    left[0].clone_from(&whole[0]);
    assert_eq!(left, whole);
}

#[test]
fn a_row_that_cant_be_read_hides_only_itself() {
    for (section, id, said, shown) in [
        (
            "galactic_object",
            1,
            "system 1 can't be read: '=' after '=' at byte 13 []",
            &[1][..],
        ),
        (
            "country",
            0,
            "country 0 can't be read: '=' after '=' at byte 13 []",
            &[459],
        ),
        (
            "sectors",
            0,
            "sector 0 can't be read: '=' after '=' at byte 13 []",
            &[],
        ),
        (
            "natural_wormholes",
            1,
            "wormhole 1 can't be read: '=' after '=' at byte 13 []",
            &[588],
        ),
        (
            "starbase_mgr",
            0,
            "starbase 0 can't be read: '=' after '=' at byte 14 [459]",
            &[459],
        ),
        (
            "bypasses",
            10,
            "bypasses 10 can't be read: '=' after '=' at byte 14 []",
            &[588],
        ),
        (
            "ships",
            0,
            "ship 0 can't be read: '=' after '=' at byte 13 []",
            &[459],
        ),
        (
            "ships",
            42,
            "ship 42 can't be read: '=' after '=' at byte 6091164 [196]",
            &[196],
        ),
        (
            "fleet",
            42,
            "fleet 42 can't be read: '=' after '=' at byte 14 [2]",
            &[2],
        ),
        (
            "megastructures",
            1,
            "megastructure 1 can't be read: '=' after '=' at byte 13 []",
            &[17],
        ),
        (
            "orbital_line",
            0,
            "orbital_line 0 can't be read: '=' after '=' at byte 13 [349]",
            &[349],
        ),
        (
            "archaeological_sites",
            0,
            "archaeological_sites 0 can't be read: '=' after '=' at byte 14 []",
            &[23],
        ),
        (
            "planets",
            360,
            "planet 360 can't be read: '=' after '=' at byte 16 [1]",
            &[1],
        ),
        // The capital of the player's empire, its colony, and a deposit on it.
        (
            "planets",
            553_648_128,
            "planet 553648128 can't be read: '=' after '=' at byte 22 []",
            &[459],
        ),
        (
            "colony",
            553_648_128,
            "colony 553648128 can't be read: '=' after '=' at byte 767063 [459]",
            &[459],
        ),
        (
            "deposit",
            2900,
            "deposit 2900 can't be read: '=' after '=' at byte 10412152 [459]",
            &[459],
        ),
    ] {
        check(section, spoilt(section, id), &[said], These(shown));
    }
}

/// A deposit is read with the body that lists it.
#[test]
fn a_deposit_that_no_body_lists_is_no_issue() {
    check("deposit 5", spoilt("deposit", 5), &[], These(&[]));
}

#[test]
fn a_section_that_cant_be_read_leaves_the_rest_of_the_save() {
    let block = |section: &str| format!("{section} can't be read: expected a block []");
    for (section, shown) in [
        ("galaxy", These(&[])),
        ("player", These(&[])),
        ("flags", These(&[])),
        ("planets", Many(600)),
        ("starbase_mgr", Many(27)),
    ] {
        check(section, emptied(section), &[&block(section)], shown);
    }
    check(
        "galaxy_radius",
        |gamestate| {
            let (from, with) = ("\ngalaxy_radius=459.3799", "\ngalaxy_radius=wide");
            assert!(gamestate.contains(from));
            *gamestate = gamestate.replacen(from, with, 1);
        },
        &["galaxy_radius can't be read: not a number []"],
        These(&[]),
    );
}

#[test]
fn each_of_several_that_cant_be_read_is_an_issue_of_its_own() {
    check(
        "a site, a fleet and a position",
        |gamestate| {
            spoil(gamestate, "archaeological_sites", 0);
            spoil(gamestate, "fleet", 42);
            let (from, with) = ("x=256.41", "x=far");
            rewrite(gamestate, "galactic_object", 1, from, with);
        },
        &[
            "archaeological_sites 0 can't be read: '=' after '=' at byte 14 []",
            "part of system 1 can't be read: coordinate.x is not a number [1]",
            "fleet 42 can't be read: '=' after '=' at byte 14 [2]",
        ],
        These(&[1, 2, 23]),
    );
}
