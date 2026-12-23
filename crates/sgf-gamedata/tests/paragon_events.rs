//! The paragons an add starts the story of: Sero and Seralune, whose hire leaves an event waiting
//! that needs nothing an add doesn't write.

use sgf_core::ops::{FlagHolder, Op};
use sgf_core::session::Session;
use sgf_core::views::leader_roster::ParagonStory;
use sgf_gamedata::GameData;
use sgf_gamedata::paragons::{ParagonOffer, ParagonState};

use crate::common;
use crate::paragons::{PLAIN, install, only, window};

const PLAYER: u32 = 0;
const OTHER: u32 = 1;
/// A country of the 4.6 sample without a capital or an event module.
const HIDDEN: u32 = 30;

const EVENTS: &str = "
country_event = { id = nomads.1522 hide_window = yes }
country_event = { id = nomads.1585 option = { name = OK } }
country_event = { id = nomads.77 option = { name = OK } }
";
const SERALUNE: &str = "
	set_country_flag = hired_nomadic_princess
	set_global_flag = hired_nomadic_paragon_6
	country_event = { id = nomads.1585 days = 700 random = 120 }
";

/// An install whose `who` has the leader flag `who`, hired with `hire`.
fn hiring(who: &str, hire: &str, events: &str) -> (tempfile::TempDir, GameData) {
    let made = format!("set_leader_flag = {who}");
    install(&(window("nomads.1", who, PLAIN, &made, hire) + events))
}

/// The story of an offer, the events it leaves, the flags of the empire and what is left out.
type Told<'o> = (
    ParagonStory,
    Vec<(&'o str, u32)>,
    Vec<&'o str>,
    Vec<&'o str>,
);

fn told(offer: &ParagonOffer) -> Told<'_> {
    let ParagonOffer::Add {
        paragon,
        story,
        left_out,
        ..
    } = offer
    else {
        panic!("{offer:?}");
    };
    (
        *story,
        (paragon.events.iter())
            .map(|waiting| (waiting.event.as_str(), waiting.days))
            .collect(),
        paragon.country_flags.iter().map(String::as_str).collect(),
        left_out.iter().map(String::as_str).collect(),
    )
}

/// The days are the script's own, less what it adds at random.
#[test]
fn the_event_a_hire_leaves_waiting_starts_the_story() {
    let sero = "
	set_country_flag = hired_nomadic_naturalist
	country_event = { id = nomads.1522 days = 1 }
";
    for (who, hire, story, event, flag) in [
        (
            "nomadic_naturalist",
            sero,
            ParagonStory::Sero,
            ("nomads.1522", 1),
            "hired_nomadic_naturalist",
        ),
        (
            "nomadic_princess",
            SERALUNE,
            ParagonStory::Seralune,
            ("nomads.1585", 700),
            "hired_nomadic_princess",
        ),
    ] {
        let (_dir, gd) = hiring(who, hire, EVENTS);
        let views = gd.paragon_views();
        let (read, events, flags, left_out) = told(&only(&views, who).offer);
        assert_eq!((read, events, flags), (story, vec![event], vec![flag]));
        assert!(
            !left_out.iter().any(|l| l.contains("country_flag")),
            "{left_out:?}"
        );
    }
}

/// Never the flag without the event, nor the event without the flag.
#[test]
fn a_hire_that_starts_another_story_or_half_of_one_starts_none() {
    let flag = "set_country_flag = hired_nomadic_princess";
    let event = "country_event = { id = nomads.1585 days = 720 }";
    let some = format!("if = {{ limit = {{ is_ai = no }} {event} }}");
    let both = format!("{flag} {event}");
    for (who, hire, events) in [
        (
            "nomadic_princess",
            flag.to_owned() + " begin_event_chain = { }",
            EVENTS,
        ),
        ("nomadic_princess", event.to_owned(), EVENTS),
        ("nomadic_princess", format!("{flag} {some}"), EVENTS),
        (
            "nomadic_princess",
            format!("{flag} country_event = {{ id = nomads.77 days = 720 }}"),
            EVENTS,
        ),
        ("nomadic_princess", both.clone(), ""),
        ("sgf_princess", both, EVENTS),
    ] {
        let (_dir, gd) = hiring(who, &hire, events);
        let views = gd.paragon_views();
        let (story, events, flags, _) = told(&only(&views, who).offer);
        assert_eq!(story, ParagonStory::NotStarted, "{who}: {hire}");
        assert!(events.is_empty() && flags.is_empty(), "{who}: {hire}");
    }
}

/// An empire that has no capital, or has had her story, is offered her without it.
#[test]
fn a_story_that_cannot_start_in_the_empire_is_left_out_there() {
    let (_dir, gd) = hiring("nomadic_princess", SERALUNE, EVENTS);
    let offer = |session: &Session, country| {
        let rows = gd.paragon_choices(gd.paragon_views(), session, country);
        let mut rows = rows.expect("the paragons").into_iter();
        let row = rows
            .find(|row| row.key == "nomadic_princess")
            .expect("a row");
        assert_eq!(row.state, ParagonState::Absent);
        row.version.offer
    };
    let mut session = common::open_4_6();
    let here = offer(&session, PLAYER);
    let (story, events, flags, _) = told(&here);
    assert_eq!(story, ParagonStory::Seralune);
    assert_eq!(events, [("nomads.1585", 700)]);
    assert_eq!(flags, ["hired_nomadic_princess"]);

    session.apply(can_die(OTHER)).expect("the flag");
    for country in [HIDDEN, OTHER] {
        let there = offer(&session, country);
        let (story, events, flags, left_out) = told(&there);
        assert_eq!(story, ParagonStory::NotStarted, "{country}");
        assert!(events.is_empty() && flags.is_empty());
        assert!(left_out.contains(&"set_country_flag hired_nomadic_princess"));
    }
    session.undo().expect("undo").expect("the flag");

    let ParagonOffer::Add { paragon, .. } = here else {
        unreachable!()
    };
    let country = PLAYER;
    session
        .apply(Op::AddParagon { country, paragon })
        .expect("she joins with her story");

    // Moving her takes a waiting story along, but not to an empire that can't have it.
    let leaves_story = |session: &Session, country| {
        let rows = gd.paragon_choices(gd.paragon_views(), session, country);
        let mut rows = rows.expect("the paragons").into_iter();
        let row = rows
            .find(|row| row.key == "nomadic_princess")
            .expect("a row");
        match row.state {
            ParagonState::Alive { leaves_story, .. } => leaves_story,
            state => panic!("{state:?}"),
        }
    };
    for (country, leaves) in [(PLAYER, false), (OTHER, false), (HIDDEN, true)] {
        assert_eq!(leaves_story(&session, country), leaves, "{country}");
    }
    session.apply(can_die(OTHER)).expect("the flag");
    assert!(leaves_story(&session, OTHER));
}

/// The flag the game sets on an empire as her story ends or she dies.
fn can_die(country: u32) -> Op {
    Op::AddFlag {
        holder: FlagHolder::Country { country },
        name: "princess_can_die".to_owned(),
        value: None,
    }
}
