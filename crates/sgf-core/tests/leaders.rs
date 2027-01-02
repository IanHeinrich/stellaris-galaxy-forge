//! An empire's leaders on the sample saves: whom the list holds, in which order, and what it
//! says of each.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use sgf_core::cst::{self, Node};
use sgf_core::entity::views::{EntityAddr, EntityKind};
use sgf_core::entity::{EntityError, get_entity, get_leader_empire, get_leaders};
use sgf_core::ops::Op;
use sgf_core::projections::galaxy::LocalisedNames;
use sgf_core::scan::Entity;
use sgf_core::session::Session;
use sgf_core::views::leaders::{LeaderEmpire, LeaderPosting, LeaderView};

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
        .apply(Op::SetLeaderLevel {
            leader: last,
            level: 4,
            offer: Vec::new(),
            top_level: None,
        })
        .expect("raise");
    assert_eq!(ids(&session)[0], last);
}

#[test]
fn only_a_leader_whose_names_are_whole_can_be_renamed() {
    // The leaders the player owns in each sample's text.
    for (session, count, renamable) in [
        (open_3_4(), 9, false),
        (open(), 7, true),
        (open_4_5(), 6, true),
        (open_4_6(), 6, true),
    ] {
        let found: Vec<bool> = leaders(&session, PLAYER)
            .iter()
            .map(|l| l.renamable)
            .collect();
        assert_eq!(found, vec![renamable; count]);
    }
    // The ruler's own name is whole, and the copy in its design is not.
    let mut session = common::open_edited(|gamestate| {
        let ruler = gamestate.find("\n\t671088662=\n").expect("the ruler");
        let design = ruler
            + gamestate[ruler..]
                .find("\n\t\tdesign=")
                .expect("its design");
        let copy = design + gamestate[design..].find("full_names").expect("its name");
        gamestate.replace_range(copy..copy + "full".len(), "part");
    });
    let ruler = leaders(&session, PLAYER).remove(0);
    assert!(ruler.ruler && !ruler.renamable);
    let rename = Op::RenameLeader {
        leader: ruler.id,
        name: "Ada".to_owned(),
    };
    assert!(session.apply(rename).is_err());
}

/// The governor and the carrier, its `type` and `reference`, of each colony that has a governor.
fn governed(session: &Session) -> Vec<(u32, String, u32)> {
    let src = session.doc().original();
    let colonies = session.doc().index().entities("colony");
    let governed = |colony: &Entity| {
        let bytes = colony.stmt.slice(src);
        let root = cst::parse(bytes, 0).expect("parse a colony");
        let colony = root.children().first()?;
        let id = |node: &Node, key: &str| -> Option<u32> {
            node.find(key, bytes)?.scalar_str(bytes)?.parse().ok()
        };
        let governor = id(colony, "governor").filter(|&id| id != u32::MAX)?;
        let carrier = colony.find("carrier", bytes)?;
        let kind = carrier.find("type", bytes)?.scalar_str(bytes)?;
        Some((governor, kind.to_owned(), id(carrier, "reference")?))
    };
    colonies.iter().filter_map(governed).collect()
}

/// A 4.x leader's posting to a planet names a colony, which may stand on an arkship.
#[test]
fn a_governor_is_posted_to_what_carries_the_colony() {
    let mut carriers = BTreeSet::new();
    for (sample, session, governors) in [
        ("4.4", open(), 20),
        ("4.5", open_4_5(), 15),
        ("4.6", open_4_6(), 2),
    ] {
        let postings: BTreeMap<u32, LeaderPosting> = session
            .graph()
            .countries
            .iter()
            .flat_map(|country| leaders(&session, country.id))
            .filter_map(|leader| Some((leader.id, leader.posting?)))
            .collect();
        let governed = governed(&session);
        assert_eq!(governed.len(), governors, "{sample}");
        for (governor, kind, id) in governed {
            let posting = &postings[&governor];
            assert_eq!(
                (&posting.kind, posting.id),
                (&kind, Some(id)),
                "{sample}: governor {governor}"
            );
            let addr = EntityAddr::new(
                match kind.as_str() {
                    "planet" => EntityKind::Planet,
                    "ship" => EntityKind::Ship,
                    _ => panic!("a colony on a {kind}"),
                },
                id,
            );
            let page = get_entity(session.doc(), addr, &[]).expect("the app can open it");
            assert_eq!(posting.name, page.name, "{sample}: governor {governor}");
            carriers.insert(kind);
        }
    }
    assert_eq!(carriers.len(), 2, "a governor of each: {carriers:?}");
}

fn posting(session: &Session, leader: u32) -> LeaderPosting {
    leaders(session, PLAYER)
        .into_iter()
        .find(|l| l.id == leader)
        .and_then(|l| l.posting)
        .expect("a posting")
}

/// The 4.6 player's governor, of colony 553648128 on planet 3. Planet 553648128 is the star.
#[test]
fn a_posting_that_leads_nowhere_has_no_name() {
    const GOVERNOR: u32 = 86;
    let at = posting(&open_4_6(), GOVERNOR);
    assert_eq!(at.id, Some(3));
    assert_eq!(at.name.expect("a name").key, "SPEC_Korinth_planet");

    let nowhere = LeaderPosting {
        kind: "planet".to_owned(),
        id: None,
        name: None,
    };
    let carrier = "\n\t\tcarrier=\n\t\t{\n\t\t\ttype=planet\n\t\t\treference=3\n";
    // Planet slot 3 of another generation, which the save does not hold.
    let other = carrier.replace("=3\n", "=16777219\n");
    let colony = |id: u32| format!("\n\t\t\ttype=planet\n\t\t\tassignment=none\n\t\t\tid={id}\n");
    for (what, from, to) in [
        ("no such planet", carrier.to_owned(), other),
        ("no such colony", colony(553_648_128), colony(0)),
    ] {
        let session = common::open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
            assert!(gamestate.contains(&from), "{what}");
            *gamestate = gamestate.replacen(&from, &to, 1);
        });
        assert_eq!(posting(&session, GOVERNOR), nowhere, "{what}");
    }

    // A 3.x save has no colonies, and there the id is the planet's.
    let ruler = posting(&open_3_4(), 0);
    assert_eq!((ruler.kind.as_str(), ruler.id), ("planet", Some(3)));
    assert_eq!(ruler.name.expect("a name").key, "NAME_Earth");
}

/// The legendary paragon of the 4.4 sample's empire 16777220.
#[test]
fn a_leader_lists_its_own_flags() {
    let leaders = leaders(&open(), 16_777_220);
    let paragon = leaders.iter().find(|l| l.id == 16_777_242);
    assert_eq!(
        paragon.expect("the paragon").flags,
        [
            "leader_death_events_blocked",
            "paragon_origin_legendary_leader",
            "immune_to_negative_traits",
            "scientists_level_5",
        ]
    );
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
fn what_leaders_dress_by_is_their_government_and_the_class_of_their_species() {
    for (session, government, authority, species) in [
        (
            open_3_4(),
            "gov_representative_democracy",
            "auth_democratic",
            1,
        ),
        (
            open_4_6(),
            "gov_theocratic_oligarchy",
            "auth_oligarchic",
            1_090_519_041,
        ),
    ] {
        let leaders = leaders(&session, PLAYER);
        let empire = get_leader_empire(session.doc(), PLAYER, &leaders);
        assert_eq!(empire.government.as_deref(), Some(government));
        assert_eq!(empire.authority.as_deref(), Some(authority));
        let classes = BTreeMap::from([(species, "HUM".to_owned())]);
        assert_eq!(empire.species_classes, classes);
        assert!(leaders.iter().all(|l| l.species == Some(species)));
    }
    let none = get_leader_empire(open().doc(), 999_999, &[]);
    assert_eq!(none, LeaderEmpire::default());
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
