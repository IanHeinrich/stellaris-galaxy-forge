//! A save with one entry in it that can't be read: it opens, the entry is an issue, the file
//! keeps it as it is, and every system that has nothing to do with it shows as it did.

use std::sync::LazyLock;

use sgf_core::projections::galaxy::GalaxyGraph;
use sgf_core::session::Session;

use crate::common;
use common::damage::{NONSENSE, empty, rewrite, row, section, spoil};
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
        ("coordinate=", "coordinates=", "has a damaged position"),
        ("x=256.41", "x=far", "has a damaged position"),
        ("x=256.41", "x=nan", "has a damaged position"),
        ("length=", "size=", "is partly damaged"),
        ("to=", "toward=", "is partly damaged"),
    ] {
        let said = format!("Elgerot #1 {said} [1]");
        check(with, in_system_1(from, with), &[&said], These(&[1]));
    }
    check(
        "a nebula's centre",
        nebula_without_a_centre,
        &["Yothmore Shroud is partly damaged [166, 182, 337]"],
        These(&[]),
    );
    check(
        "a belt",
        |gamestate| {
            let (from, with) = ("inner_radius=230", "inner_radius=wide");
            rewrite(gamestate, "galactic_object", 2, from, with);
        },
        &["Bir Zun #2 is partly damaged [2]"],
        These(&[2]),
    );
}

/// A nebula stands at the top of the file, where a value cut away leaves an `=` without a key.
#[test]
fn a_nebula_with_a_value_cut_away_leaves_the_rest_of_the_save() {
    for (from, to) in [
        ("radius=30\n", "radius=\n"),
        ("radius=30\n", "=30\n"),
        ("radius=30\n", "radius==30\n"),
    ] {
        check(
            to,
            |gamestate| {
                let nebula = section(gamestate, "nebula");
                let at = nebula.start + gamestate[nebula].find(from).expect("its radius");
                gamestate.replace_range(at..at + from.len(), to);
            },
            &["Yothmore Shroud is damaged [166, 182, 337]"],
            These(&[166, 182, 337]),
        );
    }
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
        ("galactic_object", 1, "Elgerot #1 is damaged []", &[1][..]),
        ("country", 0, "Red Giant Empire #0 is damaged []", &[459]),
        ("sectors", 0, "Korinth planet #0 is damaged []", &[]),
        ("natural_wormholes", 1, "Wormhole #1 is damaged []", &[588]),
        ("starbase_mgr", 0, "Starbase #0 is damaged [459]", &[459]),
        (
            "bypasses",
            10,
            "Wormhole or gateway #10 is damaged []",
            &[588],
        ),
        ("ships", 0, "Korinth system #0 is damaged []", &[459]),
        ("ships", 42, "Devastator V #42 is damaged [196]", &[196]),
        ("fleet", 42, "TJell Corsairs #42 is damaged [2]", &[2]),
        (
            "megastructures",
            1,
            "Mega art installation ruined #1 is damaged []",
            &[17],
        ),
        ("orbital_line", 0, "Orbit line #0 is damaged [349]", &[349]),
        (
            "archaeological_sites",
            0,
            "Dig site #0 is damaged []",
            &[23],
        ),
        ("planets", 360, "Elgerot I #360 is damaged [1]", &[1]),
        // The capital of the player's empire, its colony, and a deposit on it.
        (
            "planets",
            553_648_128,
            "Korinth system #553648128 is damaged [459]",
            &[459],
        ),
        (
            "colony",
            553_648_128,
            "Colony #553648128 is damaged [459]",
            &[459],
        ),
        ("deposit", 2900, "Deposit #2900 is damaged [459]", &[459]),
    ] {
        check(section, spoilt(section, id), &[said], These(shown));
    }
}

/// The value behind `name=` is cut away, so the next key stands where it was.
#[test]
fn an_entry_whose_name_was_cut_goes_by_its_kind() {
    let (session, _) = damaged(|gamestate| {
        let system = row(gamestate, "galactic_object", 1);
        let name = system.start + gamestate[system].find("name=").expect("its name");
        let end = name + gamestate[name..].find('}').expect("its end") + 1;
        gamestate.replace_range(name..end, "name=");
        spoil(gamestate, "galactic_object", 1);
    });
    assert_eq!(unread(&session), ["System #1 is damaged []"]);
}

/// The empire's entry can't be read, and neither can the sector that names it.
#[test]
fn a_system_of_an_empire_that_cant_be_read_still_has_its_owner() {
    let (session, _) = damaged(|gamestate| {
        spoil(gamestate, "country", 0);
        spoil(gamestate, "sectors", 0);
    });
    assert_eq!(session.graph().systems[&459].owner, Some(0));
    let empires = &session.graph().countries;
    assert!(empires.iter().all(|empire| empire.id != 0));
}

/// A deposit is read with the body that lists it.
#[test]
fn a_deposit_that_no_body_lists_is_no_issue() {
    check("deposit 5", spoilt("deposit", 5), &[], These(&[]));
}

#[test]
fn a_section_that_cant_be_read_leaves_the_rest_of_the_save() {
    for (section, said, shown) in [
        ("galaxy", "The galaxy setup is damaged []", These(&[])),
        ("player", "The list of players is damaged []", These(&[])),
        (
            "flags",
            "The list of global flags is damaged []",
            These(&[]),
        ),
        ("planets", "The list of planets is damaged []", Many(600)),
        (
            "starbase_mgr",
            "The list of starbases is damaged []",
            Many(27),
        ),
    ] {
        check(section, emptied(section), &[said], shown);
    }
    check(
        "galaxy_radius",
        |gamestate| {
            let (from, with) = ("\ngalaxy_radius=459.3799", "\ngalaxy_radius=wide");
            assert!(gamestate.contains(from));
            *gamestate = gamestate.replacen(from, with, 1);
        },
        &["The galaxy's size is damaged []"],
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
            "Dig site #0 is damaged []",
            "Elgerot #1 has a damaged position [1]",
            "TJell Corsairs #42 is damaged [2]",
        ],
        These(&[1, 2, 23]),
    );
}
