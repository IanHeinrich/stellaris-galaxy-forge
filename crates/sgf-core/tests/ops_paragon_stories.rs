//! The paragons an add starts the story of: the event left waiting on the empire and the flag the
//! hire sets beside it, and what becomes of both when the leader is moved or dismissed.

use sgf_core::entity::{EntityKind, event_story, story_can_start};
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::views::leader_roster::{NewParagon, ParagonStory, PendingEvent};

use crate::common;
use crate::ops_paragon::{ADDED, add, step};
use common::diff::round_trip;
use common::{assert_refusals, current, entity_text, holds, jariden, open_4_6, text};

const PLAYER: u32 = 0;
const OTHER: u32 = 1;
const HIRED_SERO: &str = "\t\t\thired_nomadic_naturalist=62808000\n";
const HIRED_SERALUNE: &str = "\t\t\thired_nomadic_princess=62808000\n";
/// What the game's script sets as her story gives up its last memory.
const TOLD: &str = "\t\t\tprincess_poi_every_memory=5\n";
/// A country of the 4.6 sample without an event module.
const NO_MODULE: u32 = 30;

fn paragon(target: &str, event: &str, days: u32, hired: &str) -> NewParagon {
    NewParagon {
        flags: vec![target.to_owned()],
        event_target: Some(target.to_owned()),
        global_flags: vec![target.to_owned()],
        country_flags: vec![hired.to_owned()],
        events: vec![PendingEvent {
            event: event.to_owned(),
            days,
        }],
        ..jariden()
    }
}

fn sero() -> NewParagon {
    paragon(
        "nomadic_naturalist",
        "nomads.1522",
        1,
        "hired_nomadic_naturalist",
    )
}

fn seralune() -> NewParagon {
    paragon(
        "nomadic_princess",
        "nomads.1585",
        720,
        "hired_nomadic_princess",
    )
}

fn country(session: &Session, id: u32) -> String {
    entity_text(session, EntityKind::Country, id)
}

/// The lines of `event` waiting on country `id`, each as its days and whom its scope names.
fn waiting(session: &Session, id: u32, event: &str) -> Vec<(u32, u32)> {
    let text = country(session, id);
    let number = |block: &str, key: &str| {
        let value = block.split_once(key).expect(key).1;
        let end = value.find('\n').expect("a line");
        value[..end].parse().expect("a number")
    };
    text.split(&format!("event=\"{event}\"\n"))
        .skip(1)
        .map(|block| (number(block, "days="), number(block, "\tid=")))
        .collect()
}

/// The 4.6 sample with `paragon` in the player's empire, as a file holds them, whose country then
/// has `edit` made in it.
fn served(paragon: NewParagon, edit: impl FnOnce(&mut String)) -> Session {
    let mut session = open_4_6();
    session.apply(add(PLAYER, paragon)).expect("the paragon");
    let mut gamestate = text(&session);
    edit(&mut gamestate);
    common::from_text(gamestate, session.doc().meta().to_vec())
}

/// `text` in place of the first `line` of country `id`.
fn in_country(gamestate: &mut String, id: u32, line: &str, text: &str) {
    let countries = gamestate.find("\ncountry=\n{\n").expect("the countries");
    let head = format!("\n\t{id}=\n\t{{\n");
    let start = countries + gamestate[countries..].find(&head).expect("the country");
    let at = start + gamestate[start..].find(line).expect(line);
    gamestate.replace_range(at..at + line.len(), text);
}

const FLAGS: &str = "\n\t\tflags=\n\t\t{\n";

/// The event of the player's story as fired: gone from those that wait.
fn begun(gamestate: &mut String) {
    let name = "\t\t\t\t\tevent=\"nomads.1585\"\n";
    let open = "\t\t\t\tdelayed_event=\n\t\t\t\t{\n";
    let close = "\n\t\t\t\t}\n";
    let at = gamestate.find(name).expect("the event") - open.len();
    let end = at + gamestate[at..].find(close).expect("its end") + close.len();
    gamestate.replace_range(at..end, "");
}

fn dismiss() -> Op {
    Op::RemoveLeader { leader: ADDED }
}

fn send(country: u32) -> Op {
    Op::SetLeaderEmpire {
        leader: ADDED,
        country,
    }
}

#[test]
fn a_story_waits_on_the_empire_with_the_flag_beside_it() {
    for (paragon, event, days, flag, snapshot) in [
        (sero(), "nomads.1522", 1, HIRED_SERO, "added_sero"),
        (
            seralune(),
            "nomads.1585",
            720,
            HIRED_SERALUNE,
            "added_seralune",
        ),
    ] {
        round_trip(open_4_6(), add(PLAYER, paragon.clone()));
        let mut session = step(open_4_6(), add(PLAYER, paragon), snapshot);
        let reopened = common::reopened(&mut session);
        for session in [&session, &reopened] {
            assert_eq!(waiting(session, PLAYER, event), [(days, PLAYER)]);
            assert_eq!(country(session, PLAYER).matches(flag).count(), 1);
        }
    }
}

/// One who died before their story began leaves its event, which then tells it of the next.
#[test]
fn an_event_that_waits_already_is_left_as_it_is() {
    let mut session = served(seralune(), |gamestate| {
        *gamestate = gamestate.replacen("days=720\n", "days=100\n", 1);
        // Nothing but the event and the flag is hers any more.
        *gamestate = gamestate.replace("nomadic_princess=62808000", "sgf_someone=62808000");
        *gamestate = gamestate.replacen("name=\"nomadic_princess\"", "name=\"sgf_someone\"", 1);
        *gamestate = gamestate.replacen("\"militarist1\"", "\"sgf_someone\"", 1);
    });
    session.apply(add(PLAYER, seralune())).expect("added again");
    assert_eq!(waiting(&session, PLAYER, "nomads.1585"), [(100, PLAYER)]);
}

#[test]
fn a_waiting_story_goes_where_the_leader_goes() {
    for (paragon, event, days, flag, name) in [
        (sero(), "nomads.1522", 1, HIRED_SERO, "sero"),
        (seralune(), "nomads.1585", 300, HIRED_SERALUNE, "seralune"),
    ] {
        let session = served(paragon, |gamestate| {
            *gamestate = gamestate.replacen("days=720\n", "days=300\n", 1);
        });
        assert_eq!(waiting(&session, PLAYER, event), [(days, PLAYER)]);

        round_trip(session.clone(), send(OTHER));
        let moved = step(session.clone(), send(OTHER), &format!("moved_{name}"));
        assert_eq!(waiting(&moved, PLAYER, event), []);
        assert!(!country(&moved, PLAYER).contains(flag));
        assert_eq!(waiting(&moved, OTHER, event), [(days, OTHER)]);
        assert_eq!(country(&moved, OTHER).matches(flag).count(), 1);

        round_trip(session.clone(), dismiss());
        let gone = step(session, dismiss(), &format!("dismissed_{name}"));
        assert_eq!(waiting(&gone, PLAYER, event), []);
        assert!(!country(&gone, PLAYER).contains(flag));
    }
}

/// One added since the file was opened is dismissed or moved as one the file held.
#[test]
fn an_added_story_is_moved_and_dismissed_and_each_step_undone() {
    let mut session = open_4_6();
    let mut states = Vec::new();
    for op in [add(PLAYER, seralune()), send(OTHER), dismiss()] {
        states.push(current(&session));
        session.apply(op).expect("applies");
    }
    for id in [PLAYER, OTHER] {
        assert_eq!(waiting(&session, id, "nomads.1585"), []);
        assert!(!country(&session, id).contains("hired_nomadic_princess"));
    }
    for state in states.iter().rev() {
        session.undo().expect("undo").expect("a step");
        assert!(holds(&session, state));
    }
}

/// Seralune's flag keeps her from being dismissed and her empire from hiring another of the
/// nomads, and the game takes it off when she dies. Sero's it leaves.
#[test]
fn a_story_under_way_stays_behind_but_for_seralunes_flag() {
    for op in [send(OTHER), dismiss()] {
        let session = served(seralune(), begun);
        assert!(country(&session, PLAYER).contains(HIRED_SERALUNE));
        round_trip(session.clone(), op.clone());
        let mut session = session;
        session.apply(op.clone()).expect("applies");
        for id in [PLAYER, OTHER] {
            assert!(
                !country(&session, id).contains("hired_nomadic_princess"),
                "{op:?}"
            );
        }

        let mut session = served(sero(), |gamestate| {
            *gamestate = gamestate.replacen("\"nomads.1522\"", "\"nomads.9999\"", 1);
        });
        session.apply(op.clone()).expect("applies");
        assert!(country(&session, PLAYER).contains(HIRED_SERO), "{op:?}");
        assert!(!country(&session, OTHER).contains("hired_nomadic"));
    }
}

/// Without a capital the game marks no places to visit, and an empire that has been to them all
/// is not sent again: Seralune's story would hold her there for good.
#[test]
fn a_story_that_cannot_start_is_not_taken_along() {
    let story = event_story(&seralune().flags).expect("her story");
    assert_eq!(story.story, ParagonStory::Seralune);
    let session = open_4_6();
    assert!(story_can_start(session.doc(), PLAYER, story));
    assert!(!story_can_start(session.doc(), NO_MODULE, story));
    assert!(!story_can_start(session.doc(), 999_999, story));
    for (line, now) in [
        ("\n\t\tcapital=1\n", "\n"),
        ("\n\t\tcapital=1\n", "\n\t\tcapital=4294967295\n"),
        (FLAGS, &*format!("{FLAGS}{TOLD}")),
    ] {
        let mut session = served(seralune(), |gamestate| {
            in_country(gamestate, OTHER, line, now);
        });
        assert!(!story_can_start(session.doc(), OTHER, story), "{now}");
        round_trip(session.clone(), send(OTHER));
        session.apply(send(OTHER)).expect("moved");
        for id in [PLAYER, OTHER] {
            assert_eq!(waiting(&session, id, "nomads.1585"), []);
            assert!(!country(&session, id).contains("hired_nomadic_princess"));
        }
    }
}

#[test]
fn an_event_the_save_cannot_take_is_refused() {
    let with = |event: &str, days| {
        let mut paragon = seralune();
        paragon.events[0] = PendingEvent {
            event: event.to_owned(),
            days,
        };
        paragon
    };
    assert_refusals(
        &mut open_4_6(),
        [
            (add(PLAYER, with("", 1)), "empty text for: an event"),
            (
                add(PLAYER, with("a\"b", 1)),
                "\"a\\\"b\" cannot be written as an event",
            ),
            (
                add(PLAYER, with("nomads.1585", u32::MAX)),
                "\"4294967295\" cannot be written as the days an event waits",
            ),
        ],
    );
}

/// The paragon's event and Gray's wait side by side, and each is undone alone.
#[test]
fn gray_and_a_leader_join_the_same_empire() {
    let mut session = open_4_6();
    let mut states = Vec::new();
    let species = 58;
    let leader = Box::new(common::new_leader(species));
    for op in [
        add(PLAYER, seralune()),
        Op::AddLeader {
            country: PLAYER,
            leader,
        },
        Op::AddGray { country: PLAYER },
    ] {
        states.push(current(&session));
        session.apply(op).expect("applies");
    }
    let player = country(&session, PLAYER);
    let at = |event: &str| player.find(event).expect(event);
    assert!(at("\"nomads.1585\"") < at("\"graygoo.499\""));
    for state in states.iter().rev() {
        session.undo().expect("undo").expect("a step");
        assert!(holds(&session, state));
    }
}
