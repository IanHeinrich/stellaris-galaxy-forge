//! Adding Gray: one event left waiting on an empire, which the game makes them from. The diffs
//! are snapshotted for each shape the game writes the empire's events in, undo puts the original
//! bytes back, and a second Gray is refused.

use sgf_core::entity::{GrayPresence, get_gray_presence};
use sgf_core::message::Message;
use sgf_core::ops::{Op, PreFtlRemains};
use sgf_core::session::Session;

use crate::common;
use common::diff::{round_trip, snapshot_step};
use common::fixture::GRAMMAR;
use common::{SAMPLE_4_6, assert_refusals, holds, open, open_4_5, open_4_6};

const PLAYER: u32 = 0;
const OTHER: u32 = 1;
/// An empire of the 4.4 sample whose event module holds only its chance of an anomaly.
const ONLY_CHANCE_4_4: u32 = 10;
/// A fallen empire of the 4.4 sample, whose module is empty.
const FALLEN_4_4: u32 = 15;
/// A hidden country of the 4.6 sample.
const NO_MODULE_4_6: u32 = 30;
/// A civilisation of the 4.6 sample yet to leave its planet.
const PRE_FTL_4_6: u32 = 234_881_050;
/// The gamestate line that opens the countries.
const COUNTRIES: &str = "\ncountry=\n{\n";
const MODULE: &str = "\t\t\tstandard_event_module=\n\t\t\t{\n";
const MODULE_END: &str = "\n\t\t\t}\n";

fn add(country: u32) -> Op {
    Op::AddGray { country }
}

fn presence(session: &Session) -> GrayPresence {
    get_gray_presence(session.doc(), session.graph()).expect("the countries")
}

/// Snapshots adding Gray to `country` of `session`, and checks that undoing it writes the
/// original bytes.
#[track_caller]
fn step(session: Session, country: u32, snapshot: &str) {
    round_trip(session.clone(), add(country));
    let mut session = session;
    snapshot_step(&mut session, snapshot, add(country));
    assert_eq!(presence(&session), GrayPresence::OnTheWay { country });
    let mut reopened = common::reopened(&mut session);
    assert_eq!(presence(&reopened), GrayPresence::OnTheWay { country });
    assert!(reopened.apply(add(country)).is_err());

    session.undo().expect("undo").expect("the add");
    assert!(holds(&session, session.doc().original()), "{snapshot}");
    assert_eq!(presence(&session), GrayPresence::Absent);
}

/// The 4.6 sample with `edit` made in the player's event module: the text between its opening
/// line and its closing brace.
fn with_module(edit: impl FnOnce(&str) -> String) -> Session {
    common::open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        let countries = gamestate.find(COUNTRIES).expect("the countries");
        let start = countries + gamestate[countries..].find(MODULE).expect("the module");
        let end = start + gamestate[start..].find(MODULE_END).expect("its end") + MODULE_END.len();
        let module = edit(&gamestate[start..end]);
        gamestate.replace_range(start..end, &module);
    })
}

#[test]
fn the_event_waits_after_the_others() {
    step(open_4_6(), PLAYER, "added_4_6");
    // The chance of an anomaly comes after the events.
    step(open_4_5(), PLAYER, "added_4_5");
}

#[test]
fn the_first_event_goes_ahead_of_what_else_the_module_holds() {
    step(open(), ONLY_CHANCE_4_4, "added_first_4_4");
}

#[test]
fn an_empty_module_takes_the_event() {
    step(open(), FALLEN_4_4, "added_empty_4_4");
    let emptied = with_module(|_| format!("{MODULE}\t\t\t}}\n"));
    step(emptied, PLAYER, "added_emptied_4_6");
    // No game writes it on one line.
    let one_line = with_module(|_| "\t\t\tstandard_event_module={ }\n".to_owned());
    step(one_line, PLAYER, "added_one_line_4_6");
}

/// The 4.6 sample with `text` ahead of its first event target, and `country` as another country.
fn with_gray(text: &str, country: Option<&str>) -> Session {
    common::open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        let at = gamestate.find("\nsaved_event_target=\n").expect("a target") + 1;
        gamestate.insert_str(at, text);
        if let Some(country) = country {
            let at = gamestate.find(COUNTRIES).expect("the countries") + COUNTRIES.len();
            gamestate.insert_str(at, country);
        }
    })
}

/// A second Gray would leave the first unable to change form.
#[test]
fn a_galaxy_has_one_gray() {
    let empire = |session: &mut Session, country| {
        let added = session.apply(add(country)).expect("added");
        let said = added.entry.description.to_string();
        let empire = said
            .strip_prefix("Added Gray to ")
            .and_then(|rest| rest.strip_suffix(", arriving a day into play"));
        empire.expect("to whom").to_owned()
    };
    for country in [PLAYER, OTHER] {
        let mut session = open_4_6();
        let named = empire(&mut session, country);
        let refusal = format!("Gray is already on the way to {named}.");
        assert_refusals(
            &mut session,
            [(add(PLAYER), &*refusal), (add(OTHER), &*refusal)],
        );
    }

    let country =
        "\t9000=\n\t{\n\t\tname=\n\t\t{\n\t\t\tkey=\"NAME_Gray\"\n\t\t}\n\t\ttype=\"gray\"\n\t}\n";
    let target = |kind: &str, id: u32| {
        format!(
            "saved_event_target=\n{{\n\ttype={kind}\n\tid={id}\n\topener_id=4294967295\n\tname=\"gray_owner\"\n}}\n"
        )
    };
    let named = empire(&mut open_4_6(), OTHER);
    let joined = format!("Gray has already joined {named}.");
    let present = "The save already has Gray.";
    let known = GrayPresence::Joined {
        country: Some(OTHER),
    };
    let unknown = GrayPresence::Joined { country: None };
    for (target, country, found, refusal) in [
        (target("country", OTHER), Some(country), known, &*joined),
        (target("country", OTHER), None, known, &joined),
        (target("fleet", 5), None, unknown, present),
        (String::new(), Some(country), unknown, present),
    ] {
        let mut session = with_gray(&target, country);
        assert_eq!(presence(&session), found);
        assert_refusals(
            &mut session,
            [(add(PLAYER), refusal), (add(OTHER), refusal)],
        );
    }
}

/// The first of two would be left unable to change form, so neither is written.
#[test]
fn two_grays_at_once_are_refused_whole() {
    let mut session = open_4_6();
    session.apply(add(PLAYER)).expect("added");
    let said = session.history().undo[0].description.to_string();
    session.undo().expect("undo").expect("a step");
    let empire = said.strip_prefix("Added Gray to ").expect("to whom");
    let empire = empire.strip_suffix(", arriving a day into play");
    let refusal = format!("Gray is already on the way to {}.", empire.expect("when"));
    for second in [PLAYER, OTHER] {
        let both = Op::Batch {
            description: Message::text("Added Gray twice"),
            ops: vec![add(PLAYER), add(second)],
        };
        let mut session = open_4_6();
        assert_refusals(&mut session, [(both, &*refusal)]);
        assert!(holds(&session, session.doc().original()));
    }
}

/// The event's name in a country's other text is no event waiting.
#[test]
fn only_a_waiting_event_brings_gray() {
    let session =
        with_module(|module| module.replacen("name=\"nomad_country\"", "name=\"graygoo.499\"", 1));
    assert!(common::text(&session).contains("name=\"graygoo.499\""));
    assert_eq!(presence(&session), GrayPresence::Absent);
    assert_eq!(presence(&GRAMMAR.open()), GrayPresence::Absent);
}

#[test]
fn a_country_without_events_is_refused() {
    let mut deleted = open_4_6();
    deleted
        .apply(Op::DeletePreFtl {
            country: PRE_FTL_4_6,
            leave: PreFtlRemains::Planet,
        })
        .expect("deleted");
    let refusal = format!("Country #{PRE_FTL_4_6} doesn't exist.");
    assert_refusals(&mut deleted, [(add(PRE_FTL_4_6), &*refusal)]);
    assert_refusals(
        &mut open_4_6(),
        [
            (add(999_999), "Country #999999 doesn't exist."),
            (
                add(NO_MODULE_4_6),
                &*format!(
                    "Can't leave an event waiting for Lone Defender country #{NO_MODULE_4_6}, because it has no events of its own."
                ),
            ),
        ],
    );
}
