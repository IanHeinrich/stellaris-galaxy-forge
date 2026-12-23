//! Adding a paragon to an empire of the sample saves, and telling the ones a save has: the diff
//! an add writes is snapshotted, its inverse writes the original bytes back, and one who is gone
//! is added again.

use sgf_core::entity::views::EntityKind;
use sgf_core::entity::{get_leader_empire, get_leaders, get_paragon_presence};
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::views::leader_roster::{NewParagon, ParagonHints, ParagonPresence};

use crate::common;
use common::diff::snapshot_step;
use common::fixture::GRAMMAR;
use common::{
    assert_refusals, current, holds, jariden, made_for, new_leader, open, open_4_5, open_4_6, text,
};

const PLAYER: u32 = 0;
const OTHER: u32 = 1;
/// The leader and the species an add makes in the 4.6 sample.
pub(crate) const ADDED: u32 = 113;
const SPECIES: u32 = 58;
const NEXT_GENERATION: u32 = 1 << 24;

pub(crate) fn add(country: u32, paragon: NewParagon) -> Op {
    let paragon = Box::new(paragon);
    Op::AddParagon { country, paragon }
}

/// Jariden as someone who never dies, whose age the game hides.
fn ageless() -> NewParagon {
    NewParagon {
        immortal: true,
        hide_age: true,
        ..jariden()
    }
}

fn presence(session: &Session, paragon: &NewParagon) -> ParagonPresence {
    told(session, ParagonHints::from(paragon))
}

fn told(session: &Session, hints: ParagonHints) -> ParagonPresence {
    get_paragon_presence(session.doc(), &[hints]).expect("the leaders")[0]
}

fn alive(country: u32, leader: u32) -> ParagonPresence {
    ParagonPresence::Alive { country, leader }
}

/// The 4.6 sample with `leaders` in its table, each an id and what its entry holds.
fn with_leaders(leaders: &[(u32, &str)]) -> Session {
    common::open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
        let head = "\nleaders=\n{\n";
        let at = gamestate.find(head).expect("the leaders") + head.len();
        for (id, entry) in leaders {
            gamestate.insert_str(at, &format!("\t{id}=\n\t{{\n{entry}\t}}\n"));
        }
    })
}

/// [`snapshot_step`] `op` on `session`, and check that its inverse writes the original bytes and
/// the inverse of that the edited ones. Returns the session as edited.
#[track_caller]
pub(crate) fn step(mut session: Session, op: Op, snapshot: &str) -> Session {
    let inverse = snapshot_step(&mut session, snapshot, op).inverse;
    assert!(matches!(inverse, Op::RestoreEntities { .. }));
    let edited = session.clone();
    let inverse = session.apply_inverse(inverse).expect("the inverse").inverse;
    assert!(holds(&session, session.doc().original()), "{snapshot}");
    session.apply_inverse(inverse).expect("the add again");
    assert!(holds(&session, &current(&edited)), "{snapshot}: again");
    edited
}

#[test]
fn a_paragon_comes_with_a_species_a_target_and_a_flag() {
    assert_eq!(presence(&open_4_6(), &jariden()), ParagonPresence::Absent);
    let mut session = step(open_4_6(), add(PLAYER, jariden()), "added_4_6");
    assert_eq!(presence(&session, &jariden()), alive(PLAYER, ADDED));
    let leaders = get_leaders(session.doc(), session.graph(), PLAYER).expect("the player");
    let added = leaders.iter().find(|l| l.id == ADDED).expect("added");
    assert_eq!((added.age, added.level), (45, 4));
    assert_eq!(added.species, Some(SPECIES));
    // The row an op wrote is read as those of the file are.
    let empire = get_leader_empire(session.doc(), PLAYER, &leaders);
    assert_eq!(
        empire.species_classes.get(&SPECIES).map(String::as_str),
        Some("AQUATIC")
    );
    let reopened = common::reopened(&mut session);
    assert_eq!(presence(&reopened, &jariden()), alive(PLAYER, ADDED));

    // A dead slot of the table goes first, and `leader_flags` says what they are.
    step(open(), add(PLAYER, ageless()), "added_ageless_4_4");
}

/// Everything a script may leave out is left out.
#[test]
fn a_paragon_with_nothing_optional_writes_none_of_it() {
    let bare = NewParagon {
        gender: None,
        traits: Vec::new(),
        ethic: None,
        custom_description: None,
        custom_catch_phrase: None,
        flags: Vec::new(),
        event_target: None,
        global_flags: Vec::new(),
        ..jariden()
    };
    step(open_4_5(), add(PLAYER, bare), "added_bare_4_5");
}

#[test]
fn undo_and_redo_write_exactly_what_stood() {
    for paragon in [jariden(), ageless()] {
        for session in [open(), open_4_5(), open_4_6()] {
            common::diff::round_trip(session, add(OTHER, paragon.clone()));
        }
    }
}

/// The game leaves the target and the flag of a paragon who died.
#[test]
fn a_dead_paragon_added_again_takes_their_old_target() {
    let session = common::open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
        let flags = "\nflags=\n{\n";
        assert!(gamestate.contains(flags));
        *gamestate = gamestate.replacen(
            flags,
            &format!("{flags}\tmilitarist_leader_1=62808000\n"),
            1,
        );
        let target = "\nsaved_event_target=\n";
        let dead = "\nsaved_event_target=\n{\n\ttype=leader\n\tid=16777391\n\topener_id=4294967295\n\tname=\"renowned_militarist1\"\n}";
        *gamestate = gamestate.replacen(target, &format!("{dead}{target}"), 1);
    });
    assert_eq!(presence(&session, &jariden()), ParagonPresence::Gone);
    let session = step(session, add(PLAYER, jariden()), "added_again_4_6");
    assert_eq!(presence(&session, &jariden()), alive(PLAYER, ADDED));
}

/// A dismissed paragon's id stays with the target that names it, so a leader added later is no
/// one's target.
#[test]
fn a_dismissed_paragon_is_added_again_and_each_step_undone() {
    for mut session in [open(), open_4_6()] {
        let mut states = Vec::new();
        let mut apply = |session: &mut Session, op: Op| {
            states.push(current(session));
            session.apply(op).expect("applies");
        };
        apply(&mut session, add(PLAYER, jariden()));
        let ParagonPresence::Alive { leader: first, .. } = presence(&session, &jariden()) else {
            panic!("not alive");
        };
        apply(&mut session, Op::RemoveLeader { leader: first });
        assert_eq!(presence(&session, &jariden()), ParagonPresence::Gone);
        let leader = Box::new(new_leader(SPECIES));
        let country = PLAYER;
        apply(&mut session, Op::AddLeader { country, leader });
        assert_eq!(presence(&session, &jariden()), ParagonPresence::Gone);
        apply(&mut session, add(OTHER, jariden()));
        let ParagonPresence::Alive { country, leader } = presence(&session, &jariden()) else {
            panic!("not alive");
        };
        assert_eq!(country, OTHER);
        assert_ne!(leader, first);
        assert_ne!(leader, first + NEXT_GENERATION);
        let target =
            format!("\tid={leader}\n\topener_id=4294967295\n\tname=\"renowned_militarist1\"\n");
        let saved = text(&session);
        assert!(saved.contains(&target));
        for once in [
            "\tname=\"renowned_militarist1\"\n",
            "\tmilitarist_leader_1=",
        ] {
            assert_eq!(saved.matches(once).count(), 1, "{once}");
        }
        apply(&mut session, Op::RemoveLeader { leader });

        let last = current(&session);
        let steps = states.len();
        for state in states.iter().rev() {
            session.undo().expect("undo").expect("a step");
            assert!(holds(&session, state));
        }
        for _ in 0..steps {
            session.redo().expect("redo").expect("a step");
        }
        assert!(holds(&session, &last));
    }
}

/// The template a script makes to offer a paragon has the description but not the flag. Most have
/// no country and get a `death_date`; the test below covers those a hidden country owns.
#[test]
fn a_paragon_is_told_from_the_games_template_and_from_others() {
    let description = "\t\tcustom_description=\"militarist1\"\n";
    let flag = "\t\tflags=\n\t\t{\n\t\t\trenowned_militarist1=62808000\n\t\t}\n";
    let died = "\t\tdeath_date=\"2200.01.01\"\n";
    let served = "\t\tcountry=0\n";
    let flagged = ParagonHints::from(&jariden());
    let plain = ParagonHints {
        flags: Vec::new(),
        ..flagged.clone()
    };
    use ParagonPresence::{Absent, Gone};
    for (entry, by_flag, by_description) in [
        (description.to_owned(), Absent, Absent),
        (format!("{died}{description}"), Absent, Absent),
        // A leader who is a candidate names a country that does not own them.
        (format!("{served}{flag}{description}"), Absent, Absent),
        (format!("{served}{died}{description}"), Absent, Gone),
        // One who died in service keeps the flag, and may lose the country.
        (format!("{died}{flag}{description}"), Gone, Absent),
        (format!("{died}{flag}"), Gone, Absent),
        (format!("{served}{died}{flag}{description}"), Gone, Gone),
    ] {
        let session = with_leaders(&[(900, &entry)]);
        assert_eq!(told(&session, flagged.clone()), by_flag, "{entry}");
        assert_eq!(told(&session, plain.clone()), by_description, "{entry}");
    }
    let hints = flagged;

    // Each hint tells an owned one by itself.
    let mut session = open_4_6();
    session.apply(add(OTHER, jariden())).expect("added");
    let none = ParagonHints::default();
    for hints in [
        ParagonHints {
            event_target: hints.event_target.clone(),
            ..none.clone()
        },
        ParagonHints {
            flags: hints.flags.clone(),
            ..none.clone()
        },
        ParagonHints {
            custom_description: hints.custom_description.clone(),
            ..none.clone()
        },
    ] {
        assert_eq!(told(&session, hints), alive(OTHER, ADDED));
    }
    assert_eq!(told(&session, none), ParagonPresence::Absent);
    // Paragons may share a flag, which their descriptions then tell apart.
    let other = ParagonHints {
        event_target: Some("renowned_militarist2".to_owned()),
        custom_description: Some("militarist2".to_owned()),
        flags: hints.flags,
    };
    assert_eq!(told(&session, other), ParagonPresence::Absent);
    // They may share a description, which their flags then tell apart.
    let other = ParagonHints {
        event_target: Some("renowned_militarist2".to_owned()),
        custom_description: hints.custom_description,
        flags: vec!["renowned_militarist2".to_owned()],
    };
    assert_eq!(told(&session, other), ParagonPresence::Absent);

    let scenario = GRAMMAR.open();
    assert_eq!(presence(&scenario, &jariden()), ParagonPresence::Absent);
}

/// The scripts of the shroud leave the template in a hidden country of type `faction`, which owns
/// it, while the empire that hires them gets a copy.
#[test]
fn a_template_a_hidden_country_owns_is_no_ones() {
    const HIDDEN: u32 = 9000;
    let hidden = |gamestate: &mut String, template: &str| {
        for (head, id, entry) in [
            (
                "\nleaders=\n{\n",
                900,
                format!("\t\tcountry={HIDDEN}\n\t\tcustom_description=\"militarist1\"\n{template}"),
            ),
            (
                "\ncountry=\n{\n",
                HIDDEN,
                "\t\ttype=\"faction\"\n\t\towned_leaders=\n\t\t{\n\t\t\t900 \n\t\t}\n".to_owned(),
            ),
        ] {
            let at = gamestate.find(head).expect(head) + head.len();
            gamestate.insert_str(at, &format!("\t{id}=\n\t{{\n{entry}\t}}\n"));
        }
    };
    let flagged = jariden();
    let plain = NewParagon {
        flags: Vec::new(),
        ..jariden()
    };
    // Some scripts point the target at the template, and some give it every flag.
    let every_flag = "\t\tflags=\n\t\t{\n\t\t\trenowned_militarist1=62808000\n\t\t}\n";
    for (template, targeted) in [("", false), ("", true), (every_flag, false)] {
        for paragon in [&flagged, &plain] {
            let offered = |extra: &str| {
                common::open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
                    hidden(gamestate, &format!("{template}{extra}"));
                    if targeted {
                        let head = "\nsaved_event_target=\n";
                        let target = "\nsaved_event_target=\n{\n\ttype=leader\n\tid=900\n\topener_id=4294967295\n\tname=\"renowned_militarist1\"\n}";
                        *gamestate = gamestate.replacen(head, &format!("{target}{head}"), 1);
                    }
                })
            };
            let mut session = offered("");
            assert_eq!(presence(&session, paragon), ParagonPresence::Absent);
            session
                .apply(add(OTHER, paragon.clone()))
                .expect("hired beside the template");
            let ParagonPresence::Alive { country, leader } = presence(&session, paragon) else {
                panic!("not alive");
            };
            assert_eq!(country, OTHER);
            session
                .apply(Op::RemoveLeader { leader })
                .expect("dismissed");
            assert!(!matches!(
                presence(&session, paragon),
                ParagonPresence::Alive { .. }
            ));
            session
                .apply(add(OTHER, paragon.clone()))
                .expect("added again");
            let killed = offered("\t\tdeath_date=\"2200.01.01\"\n");
            assert_eq!(presence(&killed, paragon), ParagonPresence::Absent);
        }
    }
}

#[test]
fn leader_flags_say_what_kind_of_leader_a_paragon_is() {
    for (event_leader, immortal, hide_age, bits) in [
        (false, false, false, None),
        (true, false, false, Some(449)),
        (false, true, false, Some(450)),
        (false, false, true, Some(452)),
        (true, true, true, Some(455)),
    ] {
        let paragon = NewParagon {
            event_leader,
            immortal,
            hide_age,
            ..jariden()
        };
        let mut session = open_4_6();
        session.apply(add(PLAYER, paragon)).expect("added");
        let entry = common::entity_text(&session, EntityKind::Leader, ADDED);
        let written = entry
            .lines()
            .find_map(|line| line.trim().strip_prefix("leader_flags="))
            .map(|bits| bits.parse().expect("a number"));
        assert_eq!(written, bits);
    }
}

/// Each flag is on the galaxy once, whether it is new, held already or named twice.
#[test]
fn each_global_flag_is_set_once() {
    let held = "\n\tdragon_season=62808000\n";
    for (flags, new) in [
        (&["sgf_a", "sgf_b"][..], &["sgf_a", "sgf_b"][..]),
        (&["dragon_season", "sgf_a"], &["sgf_a"]),
        (&["sgf_a", "sgf_a"], &["sgf_a"]),
        (&["dragon_season"], &[]),
    ] {
        let paragon = NewParagon {
            global_flags: flags.iter().map(|&flag| flag.to_owned()).collect(),
            ..jariden()
        };
        let mut session = open_4_6();
        assert!(text(&session).contains(held));
        session.apply(add(PLAYER, paragon)).expect("added");
        let saved = text(&session);
        assert_eq!(saved.matches("\n\tdragon_season=").count(), 1);
        let lines: String = new
            .iter()
            .map(|flag| format!("\t{flag}=62808000\n"))
            .collect();
        assert!(
            saved.contains(&format!("{held}{lines}}}\nsaved_event_target=")),
            "{flags:?}"
        );
        session.undo().expect("undo").expect("a step");
        assert!(holds(&session, session.doc().original()), "{flags:?}");
    }
}

fn with_country_flags(flags: &[&str]) -> NewParagon {
    NewParagon {
        country_flags: flags.iter().map(|&flag| flag.to_owned()).collect(),
        ..jariden()
    }
}

/// The 4.6 sample whose player has the lines `held` before their own flags, or no flags at all.
fn with_player_flags(held: Option<&str>) -> Session {
    common::open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
        let country = gamestate.find("\ncountry=\n{\n").expect("the countries");
        let block = "\n\t\tflags=\n\t\t{\n";
        let at = country
            + gamestate[country..]
                .find(block)
                .expect("the player's flags");
        match held {
            Some(lines) => gamestate.insert_str(at + block.len(), lines),
            None => {
                let close = "\n\t\t}\n";
                let end = at + gamestate[at..].find(close).expect("their end") + close.len();
                gamestate.replace_range(at + 1..end, "");
            }
        }
    })
}

/// The empire's own flags stay, and one it holds already keeps its date.
#[test]
fn each_country_flag_is_set_once_and_undone() {
    const HELD: &str = "\n\t\t\tsgf_held=1\n";
    let paragon = with_country_flags(&["sgf_a", "sgf_held", "sgf_b", "sgf_a"]);
    let held = with_player_flags(Some(&HELD[1..]));
    let session = step(held, add(PLAYER, paragon.clone()), "added_country_flags");
    let country = common::entity_text(&session, EntityKind::Country, PLAYER);
    assert!(country.contains(HELD));
    for once in ["\tsgf_a=62808000\n", "\tsgf_b=62808000\n", "\tsgf_held="] {
        assert_eq!(country.matches(once).count(), 1, "{once}");
    }

    let session = step(
        with_player_flags(None),
        add(PLAYER, paragon),
        "added_first_country_flags",
    );
    let country = common::entity_text(&session, EntityKind::Country, PLAYER);
    assert_eq!(country.matches("\n\t\tflags=\n").count(), 1);
}

/// The flags that stop a story starting halfway, or say how far it got, are the empire's, so
/// they go where the leader does.
#[test]
fn a_leader_whose_trait_starts_a_story_takes_its_flags_along() {
    const FLAGS: &str = "\t\t\tleader_visited_1st_system=5
\t\t\tleader_visited_3rd_system=6
\t\t\tsgf_held=7
";
    let served = |paragon: NewParagon| {
        let mut session = with_player_flags(Some(FLAGS));
        session.apply(add(PLAYER, paragon)).expect("the paragon");
        common::reopened(&mut session)
    };
    let moved = Op::SetLeaderEmpire {
        leader: ADDED,
        country: OTHER,
    };
    let stranded = NewParagon {
        traits: vec!["leader_trait_legendary_far_from_home".to_owned()],
        ..jariden()
    };
    let session = step(served(stranded), moved.clone(), "moved_with_story_flags");
    let country = common::entity_text(&session, EntityKind::Country, OTHER);
    assert!(country.contains("\t\t\tleader_visited_1st_system=5\n"));
    assert!(country.contains("\t\t\tleader_visited_3rd_system=6\n"));
    assert!(!country.contains("leader_visited_2nd_system"));
    assert!(!country.contains("sgf_held"));

    let session = step(served(jariden()), moved, "moved_without_story_flags");
    let country = common::entity_text(&session, EntityKind::Country, OTHER);
    assert!(!country.contains("leader_visited"));
}

#[test]
fn what_the_save_cannot_take_is_refused() {
    let mut session = common::open_edited(|gamestate| {
        let tiyanki = gamestate
            .find("\n\t18=\n\t{\n\t\tcustom_name=")
            .expect("country 18");
        let list = "\t\towned_leaders=\n";
        let at = tiyanki + gamestate[tiyanki..].find(list).expect("its leaders");
        let end = at + gamestate[at..].find("\t\t}\n").expect("their end") + 4;
        gamestate.replace_range(at..end, "");
    });
    let with = |change: fn(&mut NewParagon)| {
        let mut paragon = jariden();
        change(&mut paragon);
        add(PLAYER, paragon)
    };
    assert_refusals(
        &mut session,
        [
            (add(999_999, jariden()), "country 999999 does not exist"),
            (
                add(18, jariden()),
                "country 18 has no leaders of its own, so it takes none",
            ),
            (with(|p| p.level = 0), "a leader's level may not be zero"),
            (with(|p| p.class.clear()), "empty text for: a leader class"),
            (with(|p| p.tier.clear()), "empty text for: a leader tier"),
            (with(|p| p.name.key.clear()), "empty text for: a name"),
            (
                with(|p| made_for(p).class.clear()),
                "empty text for: a species class",
            ),
            (
                with(|p| made_for(p).name_list = Some(String::new())),
                "empty text for: a species' name list",
            ),
            (
                with(|p| made_for(p).traits.push(String::new())),
                "empty text for: a species' trait",
            ),
            (
                with(|p| p.event_target = Some(String::new())),
                "empty text for: an event target name",
            ),
            (
                with(|p| p.global_flags.push(String::new())),
                "empty text for: a flag",
            ),
            (
                with(|p| p.country_flags.push(String::new())),
                "empty text for: a flag",
            ),
        ],
    );
    for (unsafe_text, shown) in [("a\"b", "a\"b"), ("a}b", "a}b"), ("a\nb", "a\nb")] {
        let owned = || unsafe_text.to_owned();
        let mut class = jariden();
        made_for(&mut class).class = owned();
        let mut species_trait = jariden();
        made_for(&mut species_trait).traits.push(owned());
        let mut target = jariden();
        target.event_target = Some(owned());
        let mut flag = jariden();
        flag.global_flags.push(owned());
        let mut country_flag = jariden();
        country_flag.country_flags.push(owned());
        for (paragon, what) in [
            (class, "a species class"),
            (species_trait, "a species' trait"),
            (target, "an event target name"),
            (flag, "a flag"),
            (country_flag, "a flag"),
        ] {
            let message = format!("{shown:?} cannot be written as {what}");
            assert_refusals(&mut session, [(add(PLAYER, paragon), &*message)]);
        }
    }

    session.apply(add(OTHER, jariden())).expect("added");
    let name = session.history().undo[0].description.to_string();
    let named = name
        .strip_prefix("Added the paragon ")
        .and_then(|rest| rest.split(" to ").next())
        .expect("who was added");
    let empire = name.split(" to ").nth(1).expect("to whom");
    let refusal = format!("{named} already serves {empire}");
    assert_refusals(&mut session, [(add(PLAYER, jariden()), &*refusal)]);

    // Every save the game writes has global flags.
    let mut session = common::open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
        let at = gamestate.find("\nflags=\n{\n").expect("the flags") + 1;
        let end = at + gamestate[at..].find("\n}\n").expect("their end") + 3;
        gamestate.replace_range(at..end, "");
    });
    assert_refusals(
        &mut session,
        [(add(PLAYER, jariden()), "the document has no global flags")],
    );
    let no_flags = NewParagon {
        global_flags: Vec::new(),
        ..jariden()
    };
    session.apply(add(PLAYER, no_flags)).expect("added");
}
