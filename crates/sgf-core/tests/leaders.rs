//! An empire's leaders on the sample saves: whom the list holds, in which order, and what it
//! says of each.

use std::fmt::Write as _;

use sgf_core::entity::views::EntityKind;
use sgf_core::entity::{EntityError, get_leaders};
use sgf_core::projections::galaxy::LocalisedNames;
use sgf_core::session::Session;
use sgf_core::views::leaders::LeaderView;

use crate::common;
use common::fixture::GRAMMAR;
use common::{open, open_3_4, open_4_5, open_4_6};

/// The player empire in every sample.
const PLAYER: u32 = 0;

fn leaders(session: &Session, country: u32) -> Vec<LeaderView> {
    get_leaders(session.doc(), session.graph(), country).expect("the country")
}

/// Each leader as one JSON line, the way the app receives it.
fn report(session: &Session, country: u32) -> String {
    let mut out = String::new();
    for leader in leaders(session, country) {
        writeln!(out, "{}", serde_json::to_string(&leader).expect("json")).unwrap();
    }
    out
}

#[test]
fn an_empire_lists_its_ruler_council_others_and_envoys() {
    for (name, session) in [
        ("player_3_4", open_3_4()),
        ("player_4_4", open()),
        ("player_4_5", open_4_5()),
        ("player_4_6", open_4_6()),
    ] {
        common::snapshot(name, &report(&session, PLAYER));
    }
    // The 4.4 sample's Imperial empire, whose ruler has a birthday and who has an heir.
    common::snapshot("imperial_4_4", &report(&open(), 16_777_221));
}

/// The 4.4 player's scientist, which its country lists fifth.
const SCIENTIST: u32 = 687_865_873;

#[test]
fn others_go_by_level_and_then_by_the_name_the_install_gives() {
    let ids = |session: &Session| -> Vec<u32> {
        leaders(session, PLAYER)
            .iter()
            .filter(|l| !l.ruler && l.council_seat.is_none() && l.class != "envoy")
            .map(|l| l.id)
            .collect()
    };
    let mut session = common::open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
        *gamestate = gamestate.replace("\t\tcouncil_location=\n", "\t\tno_seat=\n");
    });
    session.set_names(LocalisedNames::new(|key| Some(key.to_owned())));
    let by_name = ids(&session);
    assert_eq!(by_name.len(), 3);
    session.set_names(LocalisedNames::new(|key| {
        // The names in the opposite order.
        let turned = |c: char| char::from(b'A' + b'z' - (c as u8).clamp(b'A', b'z'));
        Some(key.chars().map(turned).collect::<String>()).filter(|t| !t.contains(['[', ']']))
    }));
    let mut turned = ids(&session);
    turned.reverse();
    assert_eq!(turned, by_name);

    let last = *by_name.last().expect("three leaders");
    session
        .apply(sgf_core::ops::Op::SetLeaderLevel {
            leader: last,
            level: 4,
        })
        .expect("raise");
    assert_eq!(ids(&session)[0], last);
}

#[test]
fn a_dead_leader_and_one_the_country_does_not_own_are_left_out() {
    let sample = open();
    let count = leaders(&sample, PLAYER).len();
    let head = format!("\n\t{SCIENTIST}=\n\t{{\n");
    let session = common::open_edited(|gamestate| {
        let died = format!("{head}\t\tdeath_date=\t\t\"2206.01.01\"\n");
        *gamestate = gamestate.replacen(&head, &died, 1);
    });
    let left = leaders(&session, PLAYER);
    assert_eq!(left.len(), count - 1);
    assert!(left.iter().all(|leader| leader.id != SCIENTIST));
    let tombstone = common::open_edited(|gamestate| {
        let start = gamestate.find(&head).expect("the scientist");
        let end = start + gamestate[start..].find("\n\t}\n").expect("its end") + 3;
        gamestate.replace_range(start..end, &format!("\n\t{SCIENTIST}=none"));
    });
    assert_eq!(leaders(&tombstone, PLAYER), left);
}

#[test]
fn only_a_save_country_has_leaders() {
    let missing = |session: &Session, country: u32| {
        let error = get_leaders(session.doc(), session.graph(), country).unwrap_err();
        assert!(
            matches!(error, EntityError::NotFound(addr) if addr.kind == EntityKind::Country),
            "{error}"
        );
    };
    missing(&open(), 999_999);
    missing(&GRAMMAR.open(), PLAYER);
}
