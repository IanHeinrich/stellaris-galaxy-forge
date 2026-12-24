//! The leaders an empire may hire and what the save says of a new one, on the sample saves.

use std::collections::BTreeSet;

use sgf_core::entity::views::EntityKind;
use sgf_core::entity::{
    EntityError, get_leader_candidates, get_new_leader_defaults, get_new_leader_origin,
};
use sgf_core::session::Session;
use sgf_core::views::leader_roster::{LeaderBackground, NewLeaderDefaults, OriginPops};

use crate::common;
use crate::ops_delete_system::open_4_6_edited;
use common::edit::replace_once;
use common::fixture::GRAMMAR;
use common::{entity_text, open, open_3_4, open_4_5, open_4_6};

const PLAYER: u32 = 0;

fn text(value: &str) -> Option<String> {
    Some(value.to_owned())
}

/// The game rolls every pool on the same day, so the leaders in one share a `date_added`.
#[test]
fn an_empires_candidates_are_its_pool_in_file_order() {
    for (session, count, rolled) in [
        (open(), 12, "2205.01.01"),
        (open_4_5(), 12, "2200.01.01"),
        (open_4_6(), 9, "2200.01.01"),
    ] {
        let pool = get_leader_candidates(session.doc(), PLAYER).expect("the player");
        assert_eq!(pool.leaders.len(), count);
        assert_eq!(pool.rolled, Some(rolled.parse().expect("a date")));
        assert!(pool.leaders.iter().all(|l| l.posting.is_none() && !l.ruler));
    }
    let pool = get_leader_candidates(open().doc(), PLAYER).expect("the player");
    let ids: Vec<u32> = pool.leaders.iter().map(|leader| leader.id).collect();
    assert_eq!(
        ids,
        [
            16_777_243,
            671_088_661,
            738_197_518,
            771_751_944,
            16_777_268,
            16_777_262,
            16_777_256,
            16_777_250,
            603_979_777,
            488,
            489,
            490
        ]
    );
    // The void worms hire no one.
    let none = get_leader_candidates(open().doc(), 19).expect("the void worms");
    assert!(none.leaders.is_empty() && none.rolled.is_none());
}

#[test]
fn a_new_leaders_defaults_come_from_the_species_the_ruler_and_the_capital() {
    let defaults = |session: &Session| {
        get_new_leader_defaults(session.doc(), PLAYER)
            .expect("the player")
            .expect("one with leaders")
    };
    let planet = Some(LeaderBackground::Planet { planet: 3 });
    assert_eq!(
        defaults(&open()),
        NewLeaderDefaults {
            species: 2_868_903_937,
            portrait: "human".to_owned(),
            name_list: text("HUMAN1"),
            gender: text("not_set"),
            ethic: text("ethic_egalitarian"),
            background: planet,
            stratum: false,
        }
    );
    assert_eq!(
        defaults(&open_4_6()),
        NewLeaderDefaults {
            species: 1_090_519_041,
            portrait: "humanoid_hp_08".to_owned(),
            name_list: text("HUM1"),
            gender: text("not_set"),
            ethic: text("ethic_authoritarian"),
            background: planet,
            stratum: true,
        }
    );
    assert!(!defaults(&open_4_5()).stratum);
}

/// A pop group of the capital, planet 3, as the save's text has it.
fn group(stratum: &str, size: f64, ethics: &[(&str, f64)], jobs: &[(&str, f64)]) -> OriginPops {
    let owned = |list: &[(&str, f64)]| list.iter().map(|&(key, n)| (key.to_owned(), n)).collect();
    OriginPops {
        background: Some(LeaderBackground::Planet { planet: 3 }),
        stratum: text(stratum),
        size,
        ethics: owned(ethics),
        jobs: owned(jobs),
    }
}

/// A 4.4 save has a pop group for each ethic.
fn groups_4_4() -> Vec<OriginPops> {
    let (egalitarian, xenophile) = ("ethic_egalitarian", "ethic_xenophile");
    let trained = [
        ("physicist", 60.0),
        ("biologist", 60.0),
        ("engineer", 60.0),
        ("bureaucrat", 120.0),
        ("enforcer", 100.0),
        ("entertainer", 200.0),
        ("trader", 200.0),
        ("foundry", 150.0),
        ("artisan", 350.0),
    ];
    let working = [("technician", 600.0), ("miner", 400.0), ("farmer", 300.0)];
    vec![
        group(
            "civilian",
            200.0,
            &[(egalitarian, 200.0)],
            &[("civilian", 200.0)],
        ),
        group("worker", 1300.0, &[(egalitarian, 1300.0)], &working),
        group(
            "civilian",
            1945.0,
            &[(xenophile, 1945.0)],
            &[("civilian", 1945.0)],
        ),
        group(
            "ruler",
            200.0,
            &[(egalitarian, 200.0)],
            &[("politician", 200.0)],
        ),
        group("specialist", 1300.0, &[(egalitarian, 1300.0)], &trained),
        group("worker", 500.0, &[(xenophile, 500.0)], &[("farmer", 500.0)]),
    ]
}

/// A later save lists the ethics of a group.
fn groups_4_6() -> Vec<OriginPops> {
    let ethics = |authoritarian, spiritualist, militarist| {
        [
            ("ethic_authoritarian", authoritarian),
            ("ethic_spiritualist", spiritualist),
            ("ethic_militarist", militarist),
        ]
    };
    let trained = [
        ("physicist", 280.0),
        ("biologist", 80.0),
        ("engineer", 80.0),
        ("bureaucrat", 360.0),
        ("enforcer", 300.0),
        ("foundry", 200.0),
        ("artisan", 400.0),
        ("soldier", 200.0),
    ];
    let working = [("technician", 400.0), ("miner", 400.0), ("farmer", 600.0)];
    vec![
        group("worker", 1400.0, &ethics(495.0, 459.0, 446.0), &working),
        group(
            "civilian",
            1300.0,
            &ethics(462.0, 425.0, 413.0),
            &[("civilian", 1300.0)],
        ),
        group(
            "ruler",
            200.0,
            &ethics(70.0, 66.0, 64.0),
            &[("politician", 200.0)],
        ),
        group("specialist", 1900.0, &ethics(666.0, 625.0, 609.0), &trained),
    ]
}

#[test]
fn a_new_leaders_origin_is_the_founders_pops_on_the_capital() {
    let traits_4_4: &[&str] = &[
        "trait_organic",
        "trait_adaptive",
        "trait_nomadic",
        "trait_wasteful",
        "trait_pc_continental_preference",
    ];
    let traits_4_6: &[&str] = &["trait_organic", "trait_pc_volcanic_preference"];
    for (session, traits, groups) in [
        (open(), traits_4_4, groups_4_4()),
        (open_4_6(), traits_4_6, groups_4_6()),
    ] {
        let origin = get_new_leader_origin(session.doc(), PLAYER)
            .expect("the player")
            .expect("one with leaders");
        let defaults = get_new_leader_defaults(session.doc(), PLAYER).expect("the player");
        assert_eq!(Some(origin.defaults), defaults);
        assert_eq!(origin.species_class.as_deref(), Some("HUM"));
        assert_eq!(origin.species_traits, traits);
        assert_eq!(origin.pops, groups);
    }
    // A 3.x save keeps its pops another way, and takes no new leader.
    let old = get_new_leader_origin(open_3_4().doc(), PLAYER).expect("a 3.4 empire");
    assert_eq!(old.expect("one with leaders").pops, []);
}

/// A new leader comes from the founders' pops on any colony the empire holds, wherever its capital
/// is, and has the colony of the group they come from.
#[test]
fn a_new_leaders_origin_is_the_founders_pops_on_every_colony() {
    const FALLEN: u32 = 251_658_242;
    let owned = "\t\towned_planets=\n\t\t{\n\t\t\t2 3 4 5 6 7 \n";
    let controlled = "\t\tcontrolled_colonies=\n\t\t{\n\t\t\t2 3 4 5 6 7 \n";
    let session = open_4_6_edited(|text| {
        // An occupied colony is owned and not controlled.
        replace_once(text, controlled, &controlled.replace(" 7", ""));
        assert!(text.contains(owned));
        // The capital has none of the founders.
        let start = text.find(owned).expect("the fallen empire");
        let country = text[..start].rfind("\n\t251658242=\n").expect("its row");
        let line = "\n\t\tcapital=";
        let at = country + text[country..].find(line).expect("its capital") + line.len();
        text.replace_range(at..=at, "8");
    });
    let origin = get_new_leader_origin(session.doc(), FALLEN)
        .expect("the fallen empire")
        .expect("one with leaders");
    let from: BTreeSet<u32> = origin
        .pops
        .iter()
        .map(|pops| match pops.background {
            Some(LeaderBackground::Planet { planet }) => planet,
            other => panic!("no planet but {other:?}"),
        })
        .collect();
    let colonies: BTreeSet<u32> = (2..=6).map(|id| planet_of(&session, id)).collect();
    assert_eq!(from, colonies);
    let holds = |of: &OriginPops| of.stratum.as_deref() == Some("specialist") && of.size > 0.0;
    assert_eq!(origin.pops.iter().filter(|pops| holds(pops)).count(), 5);
}

/// The planet colony `colony` is on.
fn planet_of(session: &Session, colony: u32) -> u32 {
    let text = entity_text(session, EntityKind::Colony, colony);
    let carrier = text.split("\t\tcarrier=\n").nth(1).expect("its carrier");
    let reference = carrier.split("reference=").nth(1).expect("a planet");
    let id = reference.lines().next().expect("a line");
    id.parse().expect("an id")
}

/// An empire with no planet of its own, as a nomad's, has the ship its capital colony is on.
#[test]
fn an_arkships_empire_gives_its_ship() {
    for (session, expected) in [
        (open_4_5(), vec![(16_777_218, 12), (16_777_223, 39)]),
        (open_4_6(), vec![(1, 6)]),
    ] {
        let ship = |country: u32| {
            let found = get_new_leader_defaults(session.doc(), country).expect("a country")?;
            match found.background {
                Some(LeaderBackground::Ship { ship }) => Some((country, ship)),
                _ => None,
            }
        };
        let countries = session.graph().countries.iter();
        let ships: Vec<(u32, u32)> = countries.filter_map(|c| ship(c.id)).collect();
        assert_eq!(ships, expected);
    }
}

#[test]
fn only_a_save_country_has_candidates_and_defaults() {
    let not_found = |error: EntityError| {
        let country = |kind| kind == EntityKind::Country;
        assert!(
            matches!(error, EntityError::NotFound(addr) if country(addr.kind)),
            "{error}"
        );
    };
    for (session, country) in [(open(), 999_999), (GRAMMAR.open(), PLAYER)] {
        not_found(get_leader_candidates(session.doc(), country).unwrap_err());
        not_found(get_new_leader_defaults(session.doc(), country).unwrap_err());
    }
    let pool = get_leader_candidates(open_3_4().doc(), PLAYER).expect("a 3.4 empire");
    let tiers: Vec<Option<String>> = pool.leaders.into_iter().map(|l| l.tier).collect();
    assert_eq!(tiers, vec![None; 12]);
}
