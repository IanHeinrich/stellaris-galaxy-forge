//! The paragons an add starts the story of: the event left waiting on the empire and the flag the
//! hire sets beside it, and what becomes of both when the leader is moved or dismissed.

use sgf_core::entity::{EntityKind, event_story, get_leaders, story_can_start};
use sgf_core::ops::{NewParagon, Op};
use sgf_core::session::Session;
use sgf_core::views::leader_roster::{ParagonStory, PendingEvent};

use crate::common;
use crate::ops_paragon::{ADDED, add, step};
use common::diff::{consistent_step, round_trip};
use common::{assert_refusals, current, entity_text, holds, jariden, open_4_6, text};

const PLAYER: u32 = 0;
const OTHER: u32 = 1;
const HIRED_SERO: &str = "\t\t\thired_nomadic_naturalist=62808000\n";
const HIRED_SERALUNE: &str = "\t\t\thired_nomadic_princess=62808000\n";
/// What the game's script sets as her story gives up its last memory.
const TOLD: &str = "\t\t\tprincess_poi_every_memory=5\n";
/// What it sets as her story ends or she dies.
const CAN_DIE: &str = "\t\t\tprincess_can_die=5\n";
/// Her story under way, as 4.6.2 wrote it.
const CHAIN: &str = r#"
			event_chain=
			{
				event_chain="nomadic_princess_chain"
				scope=
				{
					type=country
					id=1
					opener_id=4294967295
					random={ 0 1000000001 }
					random_allowed=yes
					from=
					{
						type=country
						id=1
						opener_id=4294967295
						random={ 0 1000000002 }
						random_allowed=yes
					}
				}
			}
"#;
const EVENTS: &str = "\n\t\tevents=\n\t\t{\n";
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
    in_table(gamestate, "\ncountry=\n{\n", id, line, text);
}

/// `text` in place of the first `line` of entry `id` of the table `table` opens.
fn in_table(gamestate: &mut String, table: &str, id: u32, line: &str, text: &str) {
    let table = gamestate.find(table).expect("the table");
    let head = format!("\n\t{id}=\n\t{{\n");
    let start = table + gamestate[table..].find(&head).expect("the entry");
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
        (FLAGS, &*format!("{FLAGS}{CAN_DIE}")),
        (
            EVENTS,
            &*format!("{}{CHAIN}", EVENTS.trim_end_matches('\n')),
        ),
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

/// Another quest under way, or hers completed, keeps nothing from starting.
#[test]
fn only_her_own_open_chain_keeps_a_story_from_starting() {
    let story = event_story(&seralune().flags).expect("her story");
    let other = CHAIN.replace("nomadic_princess_chain", "sgf_princess_chain");
    let done = "\n\t\t\tcompleted_event_chain=\"nomadic_princess_chain\"\n";
    for record in [&other, done] {
        let session = served(sero(), |gamestate| {
            let events = format!("{}{record}", EVENTS.trim_end_matches('\n'));
            in_country(gamestate, OTHER, EVENTS, &events);
        });
        assert!(story_can_start(session.doc(), OTHER, story), "{record}");
    }
}

/// The player's empire with Seralune, her story waiting, and one more who has her leader flag.
fn two_princesses(edit: impl FnOnce(&mut String)) -> Session {
    let mut session = served(seralune(), edit);
    session.apply(second_princess()).expect("another");
    common::from_text(text(&session), session.doc().meta().to_vec())
}

fn second_princess() -> Op {
    let mut leader = common::new_leader(58);
    leader.flags = vec!["nomadic_princess".to_owned()];
    let leader = Box::new(leader);
    Op::AddLeader {
        country: PLAYER,
        leader,
    }
}

#[test]
fn a_story_stays_while_another_leader_shares_it() {
    let both = [ADDED, ADDED + 1];
    let started = [false, true];
    for (gone, started) in both.iter().flat_map(|&id| started.map(|s| (id, s))) {
        let left = both.into_iter().find(|&id| id != gone).expect("the other");
        for op in [
            Op::RemoveLeader { leader: gone },
            Op::SetLeaderEmpire {
                leader: gone,
                country: OTHER,
            },
        ] {
            let mut session = two_princesses(|gamestate| {
                if started {
                    begun(gamestate);
                }
            });
            round_trip(session.clone(), op.clone());
            session.apply(op.clone()).expect("applies");
            let days: &[(u32, u32)] = if started { &[] } else { &[(720, PLAYER)] };
            assert_eq!(waiting(&session, PLAYER, "nomads.1585"), days, "{op:?}");
            assert!(country(&session, PLAYER).contains(HIRED_SERALUNE), "{op:?}");
            assert_eq!(waiting(&session, OTHER, "nomads.1585"), []);
            assert!(!country(&session, OTHER).contains("hired_nomadic_princess"));

            let last = Op::RemoveLeader { leader: left };
            session.apply(last).expect("the last of them");
            assert_eq!(waiting(&session, PLAYER, "nomads.1585"), []);
            assert!(!country(&session, PLAYER).contains("hired_nomadic_princess"));
        }
    }
}

/// Undoing the add of one with her flag leaves her story as it was, and one that outlived her.
#[test]
fn a_leader_with_her_flag_is_undone_without_her_story() {
    let without_her = |gamestate: &mut String| {
        *gamestate = gamestate.replace("\t\t\tnomadic_princess=62808000", "\t\t\tsgf_no=62808000");
    };
    for session in [served(seralune(), |_| {}), served(seralune(), without_her)] {
        assert_eq!(waiting(&session, PLAYER, "nomads.1585"), [(720, PLAYER)]);
        round_trip(session, second_princess());
    }
}

/// Seralune commands ship 4 and another with her flag ship 3, both of the player's fleet 3.
#[test]
fn a_fleet_that_takes_all_who_share_a_story_takes_it_once() {
    const COMMANDER: u32 = 67_108_889;
    let mut session = served(seralune(), |gamestate| {
        for (table, id, line, now) in [
            (
                "\nships=\n{\n",
                4,
                "\t\tgraphical_culture=\"mammalian_01\"\n",
                format!("\t\tgraphical_culture=\"mammalian_01\"\n\t\tleader={ADDED}\n"),
            ),
            (
                "\nleaders=\n{\n",
                ADDED,
                "\t\tdate=",
                "\t\tlocation=\n\t\t{\n\t\t\ttype=ship\n\t\t\tassignment=none\n\t\t\tid=4\n\t\t\tposition=0\n\t\t}\n\t\tdate=".to_owned(),
            ),
            (
                "\nleaders=\n{\n",
                COMMANDER,
                "\t\tage=36\n",
                "\t\tage=36\n\t\tflags=\n\t\t{\n\t\t\tnomadic_princess=62808000\n\t\t}\n".to_owned(),
            ),
        ] {
            in_table(gamestate, table, id, line, &now);
        }
    });
    let op = Op::DeleteFleet { fleet: 3 };
    round_trip(session.clone(), op.clone());
    consistent_step(&mut session, "both", op);
    assert_eq!(waiting(&session, PLAYER, "nomads.1585"), []);
    let player = country(&session, PLAYER);
    assert!(!player.contains("hired_nomadic_princess"));
    let leaders = get_leaders(session.doc(), session.graph(), PLAYER).expect("the player");
    assert!(!leaders.iter().any(|l| [ADDED, COMMANDER].contains(&l.id)));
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
            (
                add(PLAYER, with("", 1)),
                "Nothing was entered for an event.",
            ),
            (
                add(PLAYER, with("a\"b", 1)),
                "Can't use \"a\\\"b\" as an event. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
            ),
            (
                add(PLAYER, with("nomads.1585", u32::MAX)),
                "Can't use 4294967295 as the days an event waits, because the game can't hold a number above 2147483647.",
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
