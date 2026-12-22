//! An empire's ethics and civics on the sample saves: the diff each change writes is
//! snapshotted, the reader shows it, and the inverse and undo write the original bytes back.

use sgf_core::entity::views::{EntityAddr, EntityKind};
use sgf_core::entity::{get_entity_source, get_government, get_leaders};
use sgf_core::ops::{Op, SavedTable};
use sgf_core::projections::galaxy::LocalisedNames;
use sgf_core::session::Session;
use sgf_core::views::government::EmpireGovernment;

use crate::common;
use common::diff::{round_trip_step, snapshot_step};
use common::{current, holds, open, open_3_4, open_4_5, open_4_6};

/// The player empire in every sample.
const PLAYER: u32 = 0;
/// An empire of each sample whose council seats the Fanatic Purifiers civic's councillor, its
/// seat and who sits there.
const PURIFIERS_4_5: (u32, u32, u32) = (53, 33_554_452, 139);
const PURIFIERS_4_6: (u32, u32, u32) = (1, 100_663_307, 100);
const PURIFIERS: &str = "civic_fanatic_purifiers";
const PURIFIERS_SEAT: &str = "councilor_fanatic_purifiers";
/// The 4.4 sample's Tiyanki, which have neither a government nor an ethos.
const CREATURES: u32 = 45;

fn ethics(country: u32, ethics: &[&str]) -> Op {
    Op::SetEmpireEthics {
        country,
        ethics: common::names(ethics),
    }
}

fn add(country: u32, civic: &str) -> Op {
    Op::AddCivic {
        country,
        civic: civic.to_owned(),
    }
}

fn remove(country: u32, civic: &str, seat: Option<&str>) -> Op {
    Op::RemoveCivic {
        country,
        civic: civic.to_owned(),
        seat: seat.map(str::to_owned),
    }
}

fn read(session: &Session, country: u32) -> EmpireGovernment {
    get_government(session.doc(), country)
        .expect("the country")
        .expect("a government")
}

/// Round-trip and snapshot `op` on `session`, then check that its inverse writes the original
/// bytes. Returns the government of `country` as edited, and the inverse.
#[track_caller]
fn change(mut session: Session, op: Op, country: u32, snapshot: &str) -> (EmpireGovernment, Op) {
    let inverse = snapshot_step(&mut session, snapshot, op).inverse;
    let edited = read(&session, country);
    session.apply_inverse(inverse.clone()).expect("the inverse");
    assert!(holds(&session, session.doc().original()), "{snapshot}");
    (edited, inverse)
}

#[test]
fn a_government_reads_with_what_its_civics_ask_of_the_empire() {
    let mut out = String::new();
    for (sample, session, country) in [
        ("3.4", open_3_4(), PLAYER),
        ("4.4", open(), PLAYER),
        ("4.4 hive mind", open(), 3),
        ("4.5", open_4_5(), PLAYER),
        ("4.6 nomads", open_4_6(), PURIFIERS_4_6.0),
    ] {
        let line = serde_json::to_string(&read(&session, country)).expect("json");
        out.push_str(&format!("{sample}: {line}\n"));
    }
    common::snapshot("read", &out);
    assert_eq!(get_government(open().doc(), CREATURES).expect("them"), None);
}

/// The save keeps `ethic="…"` lines up to 4.4 and an `ethics` list from 4.5, and an edit writes
/// the one it finds.
#[test]
fn ethics_are_written_in_the_shape_the_save_has() {
    let three = [
        "ethic_egalitarian",
        "ethic_xenophobe",
        "ethic_fanatic_pacifist",
    ];
    for (session, snapshot) in [(open_3_4(), "ethics_3_4"), (open(), "ethics_4_4")] {
        let (edited, inverse) = change(session, ethics(PLAYER, &three), PLAYER, snapshot);
        assert_eq!(edited.ethics, three);
        let old = ["ethic_fanatic_egalitarian", "ethic_xenophile"];
        assert_eq!(inverse, ethics(PLAYER, &old));
    }
    let two = ["ethic_materialist", "ethic_fanatic_xenophobe"];
    let (edited, inverse) = change(open_4_5(), ethics(PLAYER, &two), PLAYER, "ethics_4_5");
    assert_eq!(edited.ethics, two);
    assert_eq!(
        inverse,
        ethics(
            PLAYER,
            &["ethic_egalitarian", "ethic_xenophobe", "ethic_materialist"]
        )
    );
    let one = ["ethic_a_mods_own"];
    let (edited, _) = change(open_4_6(), ethics(PLAYER, &one), PLAYER, "ethics_4_6");
    assert_eq!(edited.ethics, one);
}

/// Neither the points nor the axes are the op's to judge.
#[test]
fn ethics_past_the_points_or_on_one_axis_are_taken() {
    let mut session = open_4_6();
    let odd = ["ethic_fanatic_militarist", "ethic_fanatic_pacifist"];
    round_trip_step(&mut session, "odd", ethics(PLAYER, &odd));
    assert_eq!(read(&session, PLAYER).ethics, odd);
}

#[test]
fn ethics_are_refused_for_what_would_not_read_back() {
    let mut session = open();
    let held = ["ethic_xenophile", "ethic_fanatic_egalitarian"];
    common::assert_refusals(
        &mut session,
        [
            (ethics(999_999, &held), "country 999999 does not exist"),
            (ethics(CREATURES, &held), "country 45 has no ethics"),
            (ethics(PLAYER, &held), "country 0 already has those ethics"),
            (ethics(PLAYER, &[]), "an empire keeps at least one ethic"),
            (
                ethics(PLAYER, &["ethic_xenophile", "ethic_xenophile"]),
                "\"ethic_xenophile\" is listed twice as an ethic",
            ),
            (
                ethics(PLAYER, &["ethic xenophile"]),
                "\"ethic xenophile\" cannot be written as an ethic",
            ),
            (ethics(PLAYER, &[""]), "empty text for: an ethic"),
        ],
    );
}

#[test]
fn a_civic_goes_last_and_its_removal_undoes_it() {
    const CIVIC: &str = "civic_technocracy";
    for (session, snapshot) in [
        (open_3_4(), "added_3_4"),
        (open(), "added_4_4"),
        (open_4_5(), "added_4_5"),
        (open_4_6(), "added_4_6"),
    ] {
        let before = read(&session, PLAYER);
        let (edited, inverse) = change(session, add(PLAYER, CIVIC), PLAYER, snapshot);
        assert_eq!(edited.civics.last().map(String::as_str), Some(CIVIC));
        assert_eq!(edited.civics.len(), before.civics.len() + 1);
        assert_eq!(edited.seats, before.seats);
        assert_eq!(inverse, remove(PLAYER, CIVIC, None));
    }
}

#[test]
fn a_civic_taken_out_comes_back_in_its_place() {
    let last = "civic_idealistic_foundation";
    let (edited, inverse) = change(open(), remove(PLAYER, last, None), PLAYER, "removed_last");
    assert_eq!(edited.civics, ["civic_beacon_of_liberty"]);
    assert_eq!(inverse, add(PLAYER, last));

    let first = "civic_beacon_of_liberty";
    let taken = remove(PLAYER, first, None);
    let (edited, inverse) = change(open_3_4(), taken, PLAYER, "removed_first_3_4");
    assert_eq!(edited.civics, [last]);
    assert!(matches!(inverse, Op::RestoreEntities { .. }));
}

/// The game writes the other lists of a government only when they hold something.
#[test]
fn the_list_goes_with_the_last_civic_and_comes_back_with_the_next() {
    let mut session = open_4_6();
    for civic in ["civic_astrometeorology", "civic_ascensionists"] {
        round_trip_step(&mut session, civic, remove(PLAYER, civic, None));
    }
    assert_eq!(read(&session, PLAYER).civics, [""; 0]);
    snapshot_step(&mut session, "first", add(PLAYER, "civic_technocracy"));
    assert_eq!(read(&session, PLAYER).civics, ["civic_technocracy"]);
}

#[test]
fn a_civics_seat_goes_with_it_and_the_leader_stays() {
    for (mut session, (country, seat, leader), snapshot) in [
        (open_4_5(), PURIFIERS_4_5, "seat_4_5"),
        (open_4_6(), PURIFIERS_4_6, "seat_4_6"),
    ] {
        let leaders = |session: &Session| {
            get_leaders(session.doc(), session.graph(), country).expect("the leaders")
        };
        let before = leaders(&session);
        let op = remove(country, PURIFIERS, Some(PURIFIERS_SEAT));
        let result = snapshot_step(&mut session, snapshot, op);
        let edited = read(&session, country);
        assert!(!edited.civics.iter().any(|civic| civic == PURIFIERS));
        assert!(!edited.seats.iter().any(|seat| seat == PURIFIERS_SEAT));
        assert_eq!(edited.seats.len(), 2);

        let after = leaders(&session);
        assert_eq!(after.len(), before.len());
        let sits = |list: &[sgf_core::views::leaders::LeaderView]| {
            let found = list.iter().find(|each| each.id == leader);
            found.expect("the leader").council_seat.clone()
        };
        assert_eq!(sits(&before).as_deref(), Some(PURIFIERS_SEAT));
        assert_eq!(sits(&after), None);
        let text = String::from_utf8(current(&session)).expect("text");
        assert!(text.contains(&format!("\n\t\t{seat}=none\n")));
        assert_eq!(text.matches(&format!("id={seat}\n")).count(), 0);

        let Op::RestoreEntities { entities, .. } = &result.inverse else {
            panic!("{:?}", result.inverse);
        };
        let tables: Vec<_> = entities.iter().map(|each| (each.table, each.id)).collect();
        assert!(tables.contains(&(SavedTable::Country, country)));
        assert!(tables.contains(&(SavedTable::Leader, leader)));
        assert!(tables.contains(&(SavedTable::CouncilPosition, seat)));
        session.apply_inverse(result.inverse).expect("the inverse");
        assert!(holds(&session, session.doc().original()), "{snapshot}");
    }
}

/// The seat goes from a country and a leader other edits have rewritten, and each undo puts back
/// what stood before its own edit.
#[test]
fn a_seat_goes_after_other_edits_and_each_undoes_in_turn() {
    let (country, seat, leader) = PURIFIERS_4_6;
    let mut session = open_4_6();
    let opened = current(&session);
    session
        .apply(add(country, "civic_technocracy"))
        .expect("add");
    let level = Op::SetLeaderLevel {
        leader,
        level: 7,
        offer: Vec::new(),
    };
    session.apply(level).expect("raise");
    let edited = current(&session);

    let op = remove(country, PURIFIERS, Some(PURIFIERS_SEAT));
    round_trip_step(&mut session, "after other edits", op);
    let text = String::from_utf8(current(&session)).expect("text");
    assert!(text.contains(&format!("\n\t\t{seat}=none\n")));
    let civics = read(&session, country).civics;
    assert_eq!(civics, ["civic_galactic_curators", "civic_technocracy"]);
    let leaders = get_leaders(session.doc(), session.graph(), country).expect("the leaders");
    let freed = leaders.iter().find(|each| each.id == leader);
    let freed = freed.expect("the leader");
    assert_eq!((freed.level, freed.council_seat.as_deref()), (7, None));

    session.undo().expect("undo").expect("the civic");
    assert_eq!(current(&session), edited);
    session.undo().expect("undo").expect("the level");
    session.undo().expect("undo").expect("the first civic");
    assert_eq!(current(&session), opened);
}

/// The seats every council has: 4.x's, 3.9's gestalt ones and the ruler's own.
#[test]
fn a_seat_every_council_has_stays() {
    let mut session = open();
    let civic = "civic_beacon_of_liberty";
    for seat in [
        "councilor_state_nomadic",
        "councilor_gestalt_legion",
        "councilor_gestalt_admiral",
        "councilor_gestalt_general",
        "councilor_gestalt_governor",
        "councilor_gestalt_scientist",
        "councilor_ruler_democratic",
        "councilor_ruler_imperial_transcendent",
    ] {
        let message = format!("{seat} is a council seat no civic brings, so it stays");
        let op = remove(PLAYER, civic, Some(seat));
        common::assert_refusals(&mut session, [(op, message.as_str())]);
    }
}

/// An empty seat has no leader to unseat, and a seat the empire lacks changes nothing.
#[test]
fn a_seat_may_be_empty_or_not_there() {
    let (country, seat, leader) = PURIFIERS_4_6;
    let op = || remove(country, PURIFIERS, Some(PURIFIERS_SEAT));
    let mut empty = common::open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
        *gamestate = gamestate.replacen(
            &format!("\t\t\ttype=\"{PURIFIERS_SEAT}\"\n\t\t\tleader={leader}\n"),
            &format!("\t\t\ttype=\"{PURIFIERS_SEAT}\"\n"),
            1,
        );
    });
    let address = EntityAddr::new(EntityKind::Leader, leader);
    let source = |session: &Session| {
        get_entity_source(session.doc(), address)
            .expect("them")
            .text
    };
    let before = source(&empty);
    round_trip_step(&mut empty, "an empty seat", op());
    assert_eq!(source(&empty), before);
    let text = String::from_utf8(current(&empty)).expect("text");
    assert!(text.contains(&format!("\n\t\t{seat}=none\n")));

    let mut without = open_4_6();
    let civic = "civic_ascensionists";
    let result = without
        .apply(remove(PLAYER, civic, Some("councilor_ascensionists")))
        .expect("remove");
    assert_eq!(
        result.entry.description.to_string(),
        "Removed the civic civic_ascensionists from Red Giant Empire #0"
    );
    assert_eq!(read(&without, PLAYER).seats.len(), 3);
}

#[test]
fn civics_are_refused_for_what_would_not_read_back() {
    let mut session = open();
    let held = "civic_beacon_of_liberty";
    common::assert_refusals(
        &mut session,
        [
            (add(999_999, held), "country 999999 does not exist"),
            (add(CREATURES, held), "country 45 has no government"),
            (
                add(PLAYER, held),
                "country 0 already has the civic civic_beacon_of_liberty",
            ),
            (add(PLAYER, "a b"), "\"a b\" cannot be written as a civic"),
            (
                remove(PLAYER, "civic_technocracy", None),
                "country 0 does not have the civic civic_technocracy",
            ),
            (
                remove(CREATURES, held, None),
                "country 45 has no government",
            ),
            (
                remove(PLAYER, held, Some("councilor_research")),
                "councilor_research is a council seat no civic brings, so it stays",
            ),
            (
                remove(PLAYER, held, Some("a b")),
                "\"a b\" cannot be written as a council seat",
            ),
        ],
    );
}

#[test]
fn a_change_names_ethics_and_civics_as_the_install_does() {
    let mut session = open_4_5();
    session.set_names(LocalisedNames::new(|key| {
        let word = key.strip_prefix("ethic_").or(key.strip_prefix("civic_"))?;
        Some(word.to_uppercase())
    }));
    let mut told = |op: Op| {
        let done = session.apply(op).expect("apply");
        done.entry.description.to_string()
    };
    let (country, ..) = PURIFIERS_4_5;
    assert_eq!(
        told(ethics(PLAYER, &["ethic_pacifist", "ethic_xenophile"])),
        "Changed Test Empire #0's ethics from EGALITARIAN, XENOPHOBE and MATERIALIST to PACIFIST and XENOPHILE"
    );
    assert_eq!(
        told(add(PLAYER, "civic_technocracy")),
        "Added the civic TECHNOCRACY to Test Empire #0"
    );
    let taken = told(remove(country, PURIFIERS, Some(PURIFIERS_SEAT)));
    assert!(
        taken.starts_with("Removed the civic FANATIC_PURIFIERS and its council seat from "),
        "{taken}"
    );
}
