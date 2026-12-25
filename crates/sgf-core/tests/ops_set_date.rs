//! Moving a save's date: every dated value moves by the same days and nothing else does, on
//! each sample save, alone and among other ops, and undo puts the bytes back.

use std::collections::BTreeMap;
use std::path::PathBuf;

use sgf_core::archive;
use sgf_core::cst;
use sgf_core::date::GameDate;
use sgf_core::lexer::{TokenKind, tokens};
use sgf_core::message::Message;
use sgf_core::ops::{FlagHolder, Op};
use sgf_core::scan::{scan, unquote};
use sgf_core::session::Session;
use sgf_core::views::FlagValue;

use crate::common;
use common::diff::{consistent_step, meta_diff};
use common::edit::{ALARI, insert_after, replace_once, system_text};
use common::examples::one_of_each;
use common::{
    SAMPLE_4_5, assert_refusals, current, from_text, holds, open, open_3_4, open_4_5, open_4_6,
    open_edited_sample, reopened, snapshot,
};

/// What a late save holds that no sample does: votes in the galactic community, whose dates
/// are bare, a pop faction's day count, a storm's hash, which is no date, and a notification
/// whose text gives a date.
const LATE_GAME: &str = r#"resolution=
{
	17=
	{
		type="resolution_mutualdefense_renegade_containment"
		voting=
		{
			67=2199.12.02
			16777218=2200.09.21
		}
	}
}
pop_factions=
{
	50331651=
	{
		country=0
		type="supremacist"
		unformable_since=792370
		flags=
		{
			synth_queen_player_can_see_name=62808000
		}
	}
}
storms=
{
	storms=
	{
		3=
		{
			hash=792370
		}
	}
}
message=
{
	type="RULER_ELECTED"
	variables=
	{
		
		{
			key="TIME"
			value="2211.01.01"
		}
 
		{
			key="LEADER"
			value="Linntyla"
		}
 
	}
	date=	"2201.01.01"
}
"#;

fn late_game() -> Session {
    open_edited_sample(SAMPLE_4_5, |gamestate, _| gamestate.push_str(LATE_GAME))
}

/// The dates the game writes for "never".
const NEVER: [&str; 3] = ["0.01.01", "-5070.07.21", "9999.01.01"];

fn date(text: &str) -> GameDate {
    text.parse().unwrap_or_else(|e| panic!("{e}"))
}

fn set(text: &str) -> Op {
    Op::SetDate { date: date(text) }
}

/// The date in `meta`.
fn today(session: &Session) -> GameDate {
    date(
        &archive::parse_meta(session.doc().meta())
            .expect("read meta")
            .date,
    )
}

fn issues_save() -> Session {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/issues.sav");
    Session::open(PathBuf::from(path)).expect("open issues.sav")
}

/// Each value of `bytes`, with the keys it stands under joined by `/` and ids as `#`, in file
/// order.
fn values(bytes: &[u8]) -> Vec<(String, &[u8])> {
    let shown = |key: &[u8]| match key.iter().all(u8::is_ascii_digit) {
        true => "#".to_owned(),
        false => String::from_utf8_lossy(unquote(key)).into_owned(),
    };
    let mut path: Vec<String> = Vec::new();
    let mut found = Vec::new();
    let mut scalar: Option<&[u8]> = None;
    let mut key: Option<String> = None;
    for token in tokens(bytes, 0) {
        match token.kind {
            TokenKind::Eq | TokenKind::Cmp(_) => key = scalar.take().map(shown),
            kind => {
                if let Some(item) = scalar.take() {
                    found.push((path.join("/"), item));
                }
                match kind {
                    TokenKind::LBrace => path.push(key.take().unwrap_or_else(|| "_".to_owned())),
                    TokenKind::RBrace => {
                        path.pop();
                    }
                    _ => match key.take() {
                        Some(key) => {
                            let at = [&path[..], &[key]].concat().join("/");
                            found.push((at, token.span.slice(bytes)));
                        }
                        None => scalar = Some(token.span.slice(bytes)),
                    },
                }
            }
        }
    }
    found
}

/// A date, quoted or bare.
fn as_date(value: &[u8]) -> Option<GameDate> {
    std::str::from_utf8(unquote(value)).ok()?.parse().ok()
}

fn as_number(value: &[u8]) -> Option<i64> {
    std::str::from_utf8(value).ok()?.parse().ok()
}

fn in_flags(path: &str) -> bool {
    path.split('/').rev().skip(1).any(|key| key == "flags")
}

/// Assert `after` is `before` with every date and flag hour `days` later, but for the dates
/// that mean "never" and the countdowns, and nothing else changed. Returns, for each path, how
/// many values moved, the first of them and what it became.
#[track_caller]
fn assert_moved(before: &[u8], after: &[u8], days: i64) -> BTreeMap<String, (usize, String)> {
    let (before, after) = (values(before), values(after));
    assert_eq!(before.len(), after.len(), "values came or went");
    let mut moved: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for ((path, was), (_, now)) in before.iter().zip(&after) {
        let shown = String::from_utf8_lossy(was);
        let expected = if let Some(date) = as_date(was) {
            let never = NEVER.contains(&date.to_string().as_str());
            let to = date.add_days(if never { 0 } else { days });
            shown.replace(&date.to_string(), &to.expect("a date").to_string())
        } else if let Some(hours) = as_number(was).filter(|_| in_flags(path)) {
            let countdown = path.ends_with("/flag_days");
            (hours + if countdown { 0 } else { days * 24 }).to_string()
        } else if let Some(day) = as_number(was).filter(|_| path.ends_with("/unformable_since")) {
            (day + days).to_string()
        } else {
            shown.clone().into_owned()
        };
        assert_eq!(String::from_utf8_lossy(now), expected, "{path}={shown}");
        if was != now {
            let (count, _) = moved
                .entry(path.clone())
                .or_insert_with(|| (0, format!("{shown} -> {expected}")));
            *count += 1;
        }
    }
    moved
}

/// Each leader's age as the game works it out: the age stored on its `date`, and the whole
/// years from then to today.
fn ages(session: &Session) -> Vec<(u64, i64)> {
    let bytes = current(session);
    let index = scan(&bytes).expect("scan");
    let today = today(session);
    index
        .entities("leaders")
        .iter()
        .filter_map(|leader| {
            let src = leader.stmt.slice(&bytes);
            let root = cst::parse(src, 0).expect("parse a leader");
            let node = root.children().first()?;
            let value = |key: &str| Some(node.find(key, src)?.scalar_str(src)?.to_owned());
            let stored: i64 = value("age")?.parse().expect("an age");
            Some((leader.id, stored + today.years_since(date(&value("date")?))))
        })
        .collect()
}

#[test]
fn every_dated_value_of_each_sample_moves_a_century_and_back() {
    for (name, mut session) in [
        ("3.4", open_3_4()),
        ("4.4", open()),
        ("4.5", open_4_5()),
        ("4.6", open_4_6()),
        ("issues", issues_save()),
        ("late game", late_game()),
    ] {
        let from = today(&session);
        let to = from.add_years(100).expect("a century on");
        let before = current(&session);
        let before_meta = session.doc().meta().to_vec();
        let before_ages = ages(&session);
        assert!(before_ages.len() > 50, "{name}: leaders");

        let result = consistent_step(&mut session, name, Op::SetDate { date: to });
        assert_eq!(
            result.entry.description.to_string(),
            format!("Moved the date from {from} to {to}")
        );
        assert_eq!(result.inverse, Op::SetDate { date: from });
        let after = current(&session);
        let moved = assert_moved(&before, &after, 36_000);
        assert_eq!(moved["date"], (1, format!("\"{from}\" -> \"{to}\"")));
        assert!(moved.contains_key("flags/game_started"), "{name}");
        assert_eq!(today(&session), to, "{name}: meta");
        let meta = assert_moved(&before_meta, session.doc().meta(), 36_000);
        assert_eq!(meta.keys().collect::<Vec<_>>(), ["date"], "{name}: meta");
        assert_eq!(ages(&session), before_ages, "{name}: ages");

        session
            .apply(Op::SetDate { date: from })
            .expect("move back");
        assert!(holds(&session, &before), "{name}: moved back");
        assert_eq!(session.doc().meta(), before_meta, "{name}: moved back");
    }
}

#[test]
fn what_moves_on_the_4_6_sample() {
    let mut session = open_4_6();
    let before = current(&session);
    session.apply(set("2299.12.01")).expect("move the date");
    let days = date("2299.12.01").days_since(date("2200.01.01"));
    let mut by_path: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for (path, (count, first)) in assert_moved(&before, &current(&session), days) {
        let mut keys: Vec<&str> = path.split('/').collect();
        if let Some(at) = keys.iter().position(|key| *key == "flags") {
            keys[at + 1] = "<flag>";
        }
        by_path.entry(keys.join("/")).or_insert((0, first)).0 += count;
    }
    let lines: Vec<String> = by_path
        .iter()
        .map(|(path, (count, first))| format!("{count:>5}  {path}  {first}"))
        .collect();
    let report = format!("{}\n{}", lines.join("\n"), meta_diff(&session));
    snapshot("moved_to_2299", &report);
}

type Opener = fn() -> Session;

/// The save examples of every op but the date's, by the save each opens.
fn by_save() -> Vec<(Opener, Vec<Op>)> {
    let mut saves: Vec<(Opener, Vec<Op>)> = Vec::new();
    for example in one_of_each() {
        let Some(op) = example.save.filter(|op| op.name() != "SetDate") else {
            continue;
        };
        let open = example.open_save;
        match saves.iter_mut().find(|(o, _)| *o as usize == open as usize) {
            Some((_, ops)) => ops.push(op),
            None => saves.push((open, vec![op])),
        }
    }
    saves
}

/// Every op still finds the entity it edits once the date has moved, and undoes.
#[test]
fn every_other_op_applies_after_the_date_moves() {
    for (open, ops) in by_save() {
        let mut session = open();
        let opened = current(&session);
        let to = today(&session).add_years(-61).expect("a date");
        session.apply(Op::SetDate { date: to }).expect("the date");
        let moved = current(&session);
        for op in ops {
            let name = op.name();
            session
                .apply_inverse(op)
                .unwrap_or_else(|e| panic!("the date, then {name}: {e}"));
            session.undo().expect("undo").expect("an op to undo");
            assert!(holds(&session, &moved), "the date, then {name}, undone");
        }
        session.undo().expect("undo").expect("the date");
        assert!(holds(&session, &opened), "the date undone");
    }
}

/// The date moves what earlier ops wrote as it moves a file that held it: one op after another,
/// leaving out those an earlier one turns away.
#[test]
fn the_date_moves_what_every_other_op_wrote() {
    let (mut applied, mut refused) = (0, 0);
    for (open, ops) in by_save() {
        let mut session = open();
        let opened = current(&session);
        let mut steps = 1;
        for op in ops {
            match session.apply_inverse(op) {
                Ok(_) => steps += 1,
                Err(_) => refused += 1,
            }
        }
        applied += steps - 1;
        let edited = String::from_utf8(current(&session)).expect("utf-8");
        let mut fresh = from_text(edited, session.doc().meta().to_vec());
        let to = today(&session).add_years(-61).expect("a date");
        for session in [&mut session, &mut fresh] {
            session.apply(Op::SetDate { date: to }).expect("the date");
        }
        assert!(holds(&session, &current(&fresh)));
        assert_eq!(session.doc().meta(), fresh.doc().meta());
        for _ in 0..steps {
            session.undo().expect("undo").expect("an op to undo");
        }
        assert!(holds(&session, &opened), "every op undone");
    }
    assert!(
        applied > 8 * refused,
        "{applied} applied, {refused} refused"
    );
}

#[test]
fn a_flag_added_after_the_move_is_dated_by_it() {
    let flag = |session: &mut Session, name: &str| {
        let holder = FlagHolder::System { system: ALARI };
        session
            .apply(Op::AddFlag {
                holder,
                name: name.to_owned(),
                value: None,
            })
            .expect("add a flag");
        let system = &session.graph().systems[&ALARI];
        let flag = system.flags.iter().find(|flag| flag.name == name);
        flag.expect("the flag").value.clone()
    };
    let mut session = open_4_5();
    session.apply(set("2301.03.25")).expect("move the date");
    assert_eq!(
        flag(&mut session, "sgf_later"),
        FlagValue::Plain { date: 63_682_656 }
    );
    let mut session = reopened(&mut session);
    session.apply(set("-5071.03.25")).expect("before hour 0");
    assert_eq!(
        flag(&mut session, "sgf_before_hour_0"),
        FlagValue::Other {
            text: date("-5071.03.25").hours().to_string()
        }
    );
}

/// 4.x saves may put tabs between `date=` and its value.
#[test]
fn a_value_after_tabs_moves_and_keeps_them() {
    let mut session = open_edited_sample(SAMPLE_4_5, |gamestate, meta| {
        for text in [gamestate, meta] {
            replace_once(text, "\ndate=\"2201", "\ndate=\t\t\"2201");
        }
    });
    session.apply(set("2301.03.25")).expect("move the date");
    for bytes in [current(&session), session.doc().meta().to_vec()] {
        let text = String::from_utf8(bytes).expect("utf-8");
        assert!(text.contains("\ndate=\t\t\"2301.03.25\"\n"));
    }
}

/// A bare date stays bare, a faction's day count moves by days, a flag moves whatever its name
/// is, and a storm's hash and a
/// name in a notification stay.
#[test]
fn the_dates_of_a_late_game_move_as_they_are_written() {
    let mut session = open_edited_sample(SAMPLE_4_5, |gamestate, _| {
        gamestate.push_str(&LATE_GAME.replace("Linntyla", "2211.01.01"));
    });
    let before = current(&session);
    let ended = |session: &Session| {
        let text = String::from_utf8(current(session)).expect("utf-8");
        text[text.find("\nresolution=").expect("the tables") + 1..].to_owned()
    };
    session.apply(set("2301.03.25")).expect("move the date");
    let moved = LATE_GAME
        .replace("67=2199.12.02", "67=2299.12.02")
        .replace("=2200.09.21", "=2300.09.21")
        .replace("unformable_since=792370", "unformable_since=828370")
        .replace("can_see_name=62808000", "can_see_name=63672000")
        .replacen("2211.01.01", "2311.01.01", 1)
        .replace("Linntyla", "2211.01.01")
        .replace("date=\t\"2201", "date=\t\"2301");
    assert_eq!(ended(&session), moved);
    session.undo().expect("undo").expect("the move");
    assert!(holds(&session, &before));
}

/// A record of values alone puts each step back and forward, among whole-row edits of the
/// same rows, by itself and in a batch.
#[test]
fn moves_among_other_edits_undo_and_redo_step_by_step() {
    let flag = |name: &str| Op::AddFlag {
        holder: FlagHolder::Country { country: 0 },
        name: name.to_owned(),
        value: None,
    };
    let mut session = late_game();
    let mut steps = vec![(current(&session), session.doc().meta().to_vec())];
    for op in [
        set("2101.03.25"),
        flag("sgf_first"),
        set("2301.03.25"),
        Op::Batch {
            description: Message::text("Three edits"),
            ops: vec![set("2305.01.01"), flag("sgf_second"), set("2205.01.01")],
        },
        set("2009.12.30"),
    ] {
        session.apply(op).expect("a step");
        steps.push((current(&session), session.doc().meta().to_vec()));
    }
    let stands = |session: &Session, (bytes, meta): &(Vec<u8>, Vec<u8>)| {
        holds(session, bytes) && session.doc().meta() == meta
    };
    for _ in 0..2 {
        for step in steps.iter().rev().skip(1) {
            session.undo().expect("undo").expect("a step");
            assert!(stands(&session, step));
        }
        assert!(!session.doc().is_dirty());
        for step in &steps[1..] {
            session.redo().expect("redo").expect("a step");
            assert!(stands(&session, step));
        }
    }
}

/// A date standing among a table's rows moves alone, and leaves each row for a later op.
#[test]
fn a_date_beside_a_tables_rows_moves_and_the_rows_stay_editable() {
    let mut session = open_edited_sample(SAMPLE_4_5, |gamestate, _| {
        insert_after(gamestate, &["\ncountry=\n{"], "\n\tsgf_date=\"2201.03.25\"");
    });
    session.apply(set("2301.03.25")).expect("move the date");
    session
        .apply(Op::AddFlag {
            holder: FlagHolder::Country { country: 0 },
            name: "sgf_later".to_owned(),
            value: None,
        })
        .expect("flag country 0");
    let text = String::from_utf8(current(&session)).expect("utf-8");
    assert!(text.contains("\n\tsgf_date=\"2301.03.25\"\n\t0="));
    assert!(text.contains("\t\t\tsgf_later=63682656\n"));
}

/// A name, a biography and an entry of a name list a player wrote as a date stay, beside a
/// date that moves.
#[test]
fn a_name_that_reads_as_a_date_stays() {
    const NAME: &str = "\"2201.03.25\"";
    let mut session = open_edited_sample(SAMPLE_4_5, |gamestate, meta| {
        for text in [&mut *gamestate, meta] {
            replace_once(
                text,
                "\nname=\"Test Empire\"\n",
                &format!("\nname={NAME}\n"),
            );
        }
        *gamestate = gamestate
            .replace("key=\"Test Empire\"\n", &format!("key={NAME}\n"))
            .replace("\"SPEC_Alari_system\"", NAME);
        insert_after(
            gamestate,
            &["\nspecies_db=", "\n\t{"],
            &format!("\n\t\tspecies_bio={NAME}\n\t\tstar_names={{ {NAME} }}"),
        );
    });
    let names = |session: &Session| {
        let named = |(path, value): &(String, &[u8])| {
            *value == NAME.as_bytes() && !path.ends_with("date") && !path.ends_with("_dates")
        };
        let bytes = current(session);
        let found = values(&bytes).into_iter().filter(named);
        found.map(|(path, _)| path).collect::<Vec<_>>()
    };
    let before = names(&session);
    for path in [
        "name",
        "species_db/#/species_bio",
        "species_db/#/star_names",
        "galactic_object/#/name/key",
        "country/#/name/key",
    ] {
        assert!(before.iter().any(|p| p == path), "{path} in {before:?}");
    }
    session.apply(set("2301.03.25")).expect("move the date");
    let after = names(&session);
    assert!(after.iter().all(|path| before.contains(path)), "{after:?}");
    assert!(system_text(&session, ALARI).contains(&format!("key={NAME}")));
    let meta = archive::parse_meta(session.doc().meta()).expect("read meta");
    assert_eq!((&*meta.name, &*meta.date), ("2201.03.25", "2301.03.25"));
    for path in [
        "name",
        "species_db/#/species_bio",
        "species_db/#/star_names",
    ] {
        assert!(after.iter().any(|p| p == path), "{path} in {after:?}");
    }
}

#[test]
fn the_report_of_a_move_and_of_its_undo_gives_the_date_the_save_then_has() {
    let mut session = open_4_5();
    let reported = |session: &Session, result| {
        let meta = session.edit_result(result).meta.expect("a save's meta");
        assert_eq!(
            Ok(Some(meta.clone())),
            session.open_result().map(|o| o.meta)
        );
        meta.date
    };
    let before = session
        .open_result()
        .expect("open")
        .meta
        .expect("meta")
        .date;
    let moved = session.apply(set("2400.07.09")).expect("move the date");
    assert_eq!(reported(&session, moved), "2400.07.09");
    let undone = session.undo().expect("undo").expect("an edit to undo");
    assert_eq!(reported(&session, undone), before);
}

#[test]
fn the_date_it_has_and_a_move_that_makes_a_date_mean_never_are_refused() {
    assert_refusals(
        &mut open_4_6(),
        [
            (set("2200.01.01"), "the date is already 2200.01.01"),
            (
                set("0.01.01"),
                "the date can't move to 0.01.01: a date in the save would become 0.01.01, which the game reads as never",
            ),
            (
                set("2147483647.12.30"),
                "the date can't move to 2147483647.12.30: a date in the save would pass the years the editor can write",
            ),
        ],
    );
}
