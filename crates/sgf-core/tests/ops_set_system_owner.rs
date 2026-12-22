//! A system handed to another empire, on the three samples: what is written, the graph and
//! details against a fresh open, undo and the inverse, and what is refused.

use std::collections::BTreeSet;

use sgf_core::entity::views::EntityKind;
use sgf_core::format::save::details::RawSystemDetails;
use sgf_core::ops::Op;
use sgf_core::session::{OpResult, Session};

use crate::common;
use crate::ops_remove_planet::footprint;
use common::diff::round_trip_step;
use common::edit::{insert_after, planet_text, replace_once};
use common::references::{check, described};
use common::{
    assert_refusals, current, entity_text, from_text, holds, open, open_4_5, open_4_6, open_edited,
    planet_ids, text, warm,
};

fn hand(system: u32, country: u32) -> Op {
    Op::SetSystemOwner { system, country }
}

/// A sample, the handovers that lead up to the case, and the case's own.
struct Case {
    name: &'static str,
    open: fn() -> Session,
    first: &'static [(u32, u32)],
    system: u32,
    from: u32,
    to: u32,
    /// Whether the diff is snapshotted.
    snapshot: bool,
}

impl Case {
    fn session(&self) -> Session {
        let mut session = (self.open)();
        for &(system, country) in self.first {
            session.apply(hand(system, country)).expect(self.name);
        }
        session
    }

    fn op(&self) -> Op {
        hand(self.system, self.to)
    }
}

const CASES: [Case; 12] = [
    // Colony 37 with its garrison, a starbase and four stations.
    Case {
        name: "hand_over_a_colony_4_4",
        open,
        first: &[],
        system: 718,
        from: 3,
        to: 1,
        snapshot: true,
    },
    Case {
        name: "hand_over_a_second_colony_4_4",
        open,
        first: &[],
        system: 137,
        from: 1,
        to: 3,
        snapshot: false,
    },
    // Country 1's capital with its governor, while it keeps colony 39 in system 137.
    Case {
        name: "hand_over_a_capital_4_4",
        open,
        first: &[],
        system: 99,
        from: 1,
        to: 3,
        snapshot: true,
    },
    // Fallen empires' home systems, of four starbases and of three.
    Case {
        name: "hand_over_four_starbases_4_4",
        open,
        first: &[],
        system: 246,
        from: 15,
        to: 1,
        snapshot: false,
    },
    Case {
        name: "hand_over_three_starbases_4_4",
        open,
        first: &[],
        system: 521,
        from: 16_777_230,
        to: 1,
        snapshot: false,
    },
    // The capital of an empire of one colony, once it has another. Its governor sits on
    // the council.
    Case {
        name: "hand_over_a_councillors_capital_4_4",
        open,
        first: &[(718, 16_777_227)],
        system: 311,
        from: 16_777_227,
        to: 1,
        snapshot: false,
    },
    // A pre-FTL world stands beside the colony.
    Case {
        name: "hand_over_beside_a_pre_ftl_world_4_5",
        open: open_4_5,
        first: &[(174, 16_777_220)],
        system: 40,
        from: 16_777_220,
        to: 0,
        snapshot: false,
    },
    // To a nomad empire, which has no sector, garrison or controlled planet.
    Case {
        name: "hand_over_to_an_empire_without_a_sector_4_6",
        open: open_4_6,
        first: &[],
        system: 196,
        from: 251_658_242,
        to: 1,
        snapshot: false,
    },
    Case {
        name: "hand_over_a_system_without_colonies_4_6",
        open: open_4_6,
        first: &[],
        system: 67,
        from: 251_658_242,
        to: 1,
        snapshot: true,
    },
    // To a pre-FTL country, which has neither fleets nor most of the lists.
    Case {
        name: "hand_over_to_a_country_without_lists_4_4",
        open,
        first: &[],
        system: 718,
        from: 3,
        to: 37,
        snapshot: true,
    },
    // The only colony of an AI empire, then of the player's.
    Case {
        name: "hand_over_a_last_colony_4_4",
        open,
        first: &[],
        system: 311,
        from: 16_777_227,
        to: 1,
        snapshot: false,
    },
    Case {
        name: "hand_over_the_players_last_colony_4_4",
        open,
        first: &[],
        system: 217,
        from: 0,
        to: 1,
        snapshot: false,
    },
];

/// The block at `path` in `text`, each key one tab deeper than the one before.
#[track_caller]
fn block<'t>(text: &'t str, path: &[&str]) -> &'t str {
    let mut block = text;
    for (depth, key) in path.iter().enumerate() {
        let tabs = "\t".repeat(depth);
        let open = format!("\n{tabs}{key}=\n{tabs}{{\n");
        let start = match block.starts_with(&open[1..]) {
            true => open.len() - 1,
            false => block.find(&open).unwrap_or_else(|| panic!("{path:?}")) + open.len(),
        };
        let close = format!("\n{tabs}}}\n");
        let end = start - 1 + block[start - 1..].find(&close).expect("its close");
        block = &block[start..=end];
    }
    block
}

/// The value of `key`, `depth` tabs in, on a line of its own in `block`.
fn value(block: &str, depth: usize, key: &str) -> Option<u32> {
    let line = format!("{}{key}=", "\t".repeat(depth));
    let value = block.lines().find_map(|l| l.strip_prefix(&line))?;
    value.parse().ok()
}

fn country_text(session: &Session, country: u32) -> String {
    let text = text(session);
    block(&text, &["country", &country.to_string()]).to_owned()
}

/// The ids country `country`'s list `key` holds.
fn listed(session: &Session, country: u32, key: &str) -> Vec<u32> {
    let text = country_text(session, country);
    let open = format!("\t\t{key}=\n\t\t{{\n");
    let Some(at) = text.find(&open) else {
        return Vec::new();
    };
    let ids = text[at + open.len()..].lines().next().expect("a line");
    ids.split_whitespace()
        .filter_map(|id| id.parse().ok())
        .collect()
}

/// The fleets country `country`'s `fleets_manager` lists.
fn fleets(session: &Session, country: u32) -> Vec<u32> {
    let text = country_text(session, country);
    let at = text.find("\t\tfleets_manager=\n").expect("its fleets");
    let end = at + text[at..].find("\n\t\t}\n").expect("their close");
    text[at..end]
        .lines()
        .filter_map(|line| line.trim().strip_prefix("fleet=")?.parse().ok())
        .collect()
}

/// Planet `planet`'s owner and controller.
fn holders(session: &Session, planet: u32) -> (Option<u32>, Option<u32>) {
    let text = planet_text(session, planet);
    (value(&text, 3, "owner"), value(&text, 3, "controller"))
}

fn details(session: &Session, system: u32) -> RawSystemDetails {
    let details = session.details().expect("details");
    details.raw(system).expect("the system").clone()
}

/// The graph and details of `session` are what opening its bytes would give.
#[track_caller]
fn assert_fresh(session: &Session, name: &str) {
    let fresh = warm(from_text(text(session), session.doc().meta().to_vec()));
    let (now, then) = (session.graph(), fresh.graph());
    assert_eq!(now.systems, then.systems, "{name}");
    assert_eq!(now.countries, then.countries, "{name}");
    for &id in now.systems.keys() {
        let (now, then) = (details(session, id), details(&fresh, id));
        assert_eq!(now, then, "{name}: system {id}");
    }
}

#[test]
fn a_handover_writes_what_the_owner_holds_in_the_system() {
    for case in CASES.iter().filter(|case| case.snapshot) {
        let mut session = case.session();
        let result = session.apply(case.op()).expect(case.name);
        common::snapshot(case.name, &footprint(&session, &result, true));
    }
}

#[test]
fn the_receiver_holds_what_the_owner_held() {
    for case in &CASES {
        let name = case.name;
        let mut session = warm(case.session());
        let planets = planet_ids(&session, case.system);
        let before: Vec<_> = planets.iter().map(|&p| holders(&session, p)).collect();
        assert!(before.iter().any(|&(_, held)| held == Some(case.from)));
        let was = fleets(&session, case.from);
        let had = fleets(&session, case.to);
        let result = session.apply(case.op()).expect(name);

        let owner = |id| session.graph().systems[&id].owner;
        assert_eq!(owner(case.system), Some(case.to), "{name}");
        assert_fresh(&session, name);

        let after = details(&session, case.system);
        let handed = |country: Option<u32>| match country == Some(case.from) {
            true => Some(case.to),
            false => country,
        };
        for (&planet, &(owner, controller)) in planets.iter().zip(&before) {
            let expected = (handed(owner), handed(controller));
            assert_eq!(holders(&session, planet), expected, "{name}: {planet}");
        }
        for mega in &after.megastructures {
            assert_eq!(mega.owner, Some(case.to), "{name}: {}", mega.id);
        }

        let gone: BTreeSet<u32> = fleets(&session, case.from).into_iter().collect();
        let moved: Vec<u32> = was.into_iter().filter(|f| !gone.contains(f)).collect();
        let now = fleets(&session, case.to);
        assert_eq!(now[..had.len()], had, "{name}");
        assert_eq!(
            now[had.len()..].iter().collect::<BTreeSet<_>>(),
            moved.iter().collect()
        );
        assert_eq!(now.len(), had.len() + moved.len(), "{name}");

        let edit = session.edit_result(result);
        assert!(edit.details_stale.contains(&case.system), "{name}");
    }
}

/// The ids of what a handover moves, read from the samples' bytes by the lists of the system and
/// its bodies.
struct Moved {
    system: u32,
    fleets: &'static [u32],
    /// The first and last id of each run.
    armies: &'static [(u32, u32)],
    queues: &'static [u32],
    items: &'static [u32],
}

const MOVED: [Moved; 4] = [
    Moved {
        system: 246,
        fleets: &[71, 79, 80, 81, 481],
        armies: &[(246, 271), (275, 280)],
        queues: &[82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 758, 762, 764],
        items: &[],
    },
    Moved {
        system: 521,
        fleets: &[56, 63, 64, 451, 452, 454, 455, 477],
        armies: &[(158, 229)],
        queues: &[56, 57, 58, 59, 60, 61, 62, 63, 629, 631, 635, 638, 640],
        items: &[],
    },
    Moved {
        system: 311,
        fleets: &[44, 424, 425, 426],
        armies: &[(134, 140)],
        queues: &[44, 45, 46, 47, 335, 339, 340],
        items: &[150_994_978],
    },
    Moved {
        system: 40,
        fleets: &[15, 358, 377, 378, 379, 380, 495],
        armies: &[(61, 68)],
        queues: &[14, 15, 16, 17, 203, 204, 206, 207, 208],
        items: &[],
    },
];

/// The entries of the table at `path` whose `key` is `country`.
fn naming(text: &str, path: &[&str], key: &str, country: u32) -> BTreeSet<u32> {
    let (entry, field) = ("\t".repeat(path.len()), "\t".repeat(path.len() + 1));
    let line = format!("{field}{key}={country}");
    let mut id: Option<u32> = None;
    let mut found = BTreeSet::new();
    for l in block(text, path).lines() {
        if let Some(key) = l.strip_prefix(&entry).filter(|key| !key.starts_with('\t')) {
            id = key
                .strip_suffix('=')
                .and_then(|key| key.parse().ok())
                .or(id);
        } else if l == line {
            found.extend(id);
        }
    }
    found
}

#[test]
fn a_handover_moves_every_fleet_army_queue_and_item() {
    for moved in &MOVED {
        let case = CASES.iter().find(|case| case.system == moved.system);
        let case = case.expect("a case");
        let mut session = case.session();
        let held = |session: &Session, country| {
            let text = text(session);
            [
                fleets(session, country).into_iter().collect(),
                naming(&text, &["army"], "owner", country),
                naming(
                    &text,
                    &["construction", "queue_mgr", "queues"],
                    "owner",
                    country,
                ),
                naming(
                    &text,
                    &["construction", "item_mgr", "items"],
                    "paying_country",
                    country,
                ),
            ]
        };
        let before = [case.from, case.to].map(|country| held(&session, country));
        session.apply(case.op()).expect(case.name);
        let after = [case.from, case.to].map(|country| held(&session, country));
        let expected: [BTreeSet<u32>; 4] = [
            moved.fleets.iter().copied().collect(),
            moved
                .armies
                .iter()
                .flat_map(|&(first, last)| first..=last)
                .collect(),
            moved.queues.iter().copied().collect(),
            moved.items.iter().copied().collect(),
        ];
        for (i, what) in ["fleets", "armies", "queues", "items"].iter().enumerate() {
            let name = format!("{}: {what}", case.name);
            assert_eq!(&before[0][i] - &after[0][i], expected[i], "{name} lost");
            assert_eq!(&after[1][i] - &before[1][i], expected[i], "{name} gained");
        }
    }
}

/// A capital taken with others left makes the first of those the capital, whose system reads
/// again, through undo and redo too.
#[test]
fn the_details_a_handover_changes_are_the_ones_it_names() {
    for case in &CASES {
        let name = case.name;
        let mut session = warm(case.session());
        let before = warm(case.session());
        let result = session.apply(case.op()).expect(name);
        let changed = |session: &Session| -> Vec<u32> {
            let mut changed: Vec<u32> = session
                .graph()
                .systems
                .keys()
                .copied()
                .filter(|&id| details(session, id) != details(&before, id))
                .collect();
            changed.sort_unstable();
            changed
        };
        assert_eq!(result.details_stale, changed(&session), "{name}");
        let undone = session.undo().expect(name).expect("an edit");
        assert_eq!(undone.details_stale, result.details_stale, "{name}");
        assert_eq!(changed(&session), Vec::<u32>::new(), "{name}");
        assert_eq!(
            session.graph().countries,
            before.graph().countries,
            "{name}"
        );
        let redone = session.redo().expect(name).expect("an edit");
        assert_eq!(redone.details_stale, result.details_stale, "{name}");
        assert_fresh(&session, name);
    }
}

/// The save's cross-references hold as well after a handover as before it.
#[test]
fn a_handover_breaks_no_reference() {
    for case in &CASES {
        let mut session = case.session();
        let findings = |session: &Session| described(&check(text(session).as_bytes()));
        let before = findings(&session);
        session.apply(case.op()).expect(case.name);
        let mut added = findings(&session);
        added.retain(|finding| !before.contains(finding));
        assert_eq!(added, [], "{}", case.name);
    }
}

#[test]
fn undo_and_the_inverse_put_back_every_byte() {
    for case in &CASES {
        let mut session = case.session();
        let before = current(&session);
        let result = round_trip_step(&mut session, case.name, case.op());
        let edited = current(&session);
        let restored = session.apply_inverse(result.inverse).expect(case.name);
        assert!(holds(&session, &before), "{}", case.name);
        session.apply_inverse(restored.inverse).expect(case.name);
        assert!(holds(&session, &edited), "{}", case.name);
    }
}

/// Handed back, the system is its old owner's again, and both countries list what they did.
#[test]
fn a_system_handed_back_is_its_old_owners() {
    let lists = [
        "sensor_range_fleets",
        "owned_armies",
        "owned_planets",
        "controlled_colonies",
        "controlled_planets",
    ];
    for case in &CASES[..5] {
        let name = case.name;
        let mut session = warm(case.session());
        let held = |session: &Session| {
            [case.from, case.to].map(|country| {
                let mut held: Vec<BTreeSet<u32>> = lists
                    .iter()
                    .map(|key| listed(session, country, key).into_iter().collect())
                    .collect();
                held.push(fleets(session, country).into_iter().collect());
                held
            })
        };
        let before = held(&session);
        let planets = planet_ids(&session, case.system);
        let texts = |session: &Session| -> Vec<String> {
            planets.iter().map(|&p| planet_text(session, p)).collect()
        };
        let written = texts(&session);
        session.apply(case.op()).expect(name);
        assert_ne!(held(&session), before, "{name}");
        session.apply(hand(case.system, case.from)).expect(name);
        assert_eq!(held(&session), before, "{name}");
        assert_eq!(texts(&session), written, "{name}");
        assert_fresh(&session, name);
    }
}

/// Leaders 90 and 302 govern the capitals in systems 521 and 311, and keep their council seats.
#[test]
fn a_governor_leaves_the_colony_and_stays_with_the_empire() {
    for (system, colony, leader, country, first) in [
        (521, 14, 90, 16_777_230, None),
        (311, 11, 302, 16_777_227, Some(718)),
    ] {
        let mut session = open();
        if let Some(first) = first {
            session.apply(hand(first, country)).expect("a colony");
        }
        let before = text(&session);
        let path = ["leaders", &leader.to_string()];
        let was = block(&before, &path);
        assert!(was.contains("\t\tlocation="), "{was}");
        assert!(was.contains("\t\tcouncil_location="), "{was}");
        session.apply(hand(system, 1)).expect("hand over");
        let after = text(&session);
        let now = block(&after, &path);
        let location = was.find("\t\tlocation=").expect("a location");
        let end = location + was[location..].find("\n\t\t}\n").expect("its close") + 5;
        assert_eq!(now, format!("{}{}", &was[..location], &was[end..]));
        assert_eq!(
            block(&after, &["council_positions"]),
            block(&before, &["council_positions"])
        );
        let colony = entity_text(&session, EntityKind::Colony, colony);
        assert!(!colony.contains("governor="), "{colony}");
        assert!(listed(&session, country, "owned_leaders").contains(&leader));
    }
}

/// Leader 220 put in command of army 435, of colony 37's garrison.
#[test]
fn a_garrisons_commander_leaves_the_army_and_stays_with_the_empire() {
    let commanded = || {
        open_edited(|gamestate| {
            insert_after(
                gamestate,
                &["\narmy=\n{\n", "\n\t435=\n\t{\n", "\t\tcolony=37\n"],
                "\t\tleader=220\n",
            );
            let leader = block(gamestate, &["leaders", "220"]).to_owned();
            let posted = leader.replace("\t\t\tid=421\n", "\t\t\tid=435\n");
            replace_once(gamestate, &leader, &posted);
        })
    };
    round_trip_step(&mut commanded(), "a commanded garrison", hand(718, 1));
    let mut session = commanded();
    session.apply(hand(718, 1)).expect("hand over");
    let after = text(&session);
    let army = block(&after, &["army", "435"]);
    assert_eq!(value(army, 2, "owner"), Some(1));
    assert!(!army.contains("leader="), "{army}");
    let leader = block(&after, &["leaders", "220"]);
    assert_eq!(value(leader, 2, "country"), Some(3));
    assert!(!leader.contains("\t\tlocation="), "{leader}");
    assert!(listed(&session, 3, "owned_leaders").contains(&220));
}

#[test]
fn the_first_colony_left_becomes_the_capital() {
    let mut session = open();
    let capital = |session: &Session| value(&country_text(session, 1), 2, "capital");
    assert_eq!(capital(&session), Some(1));
    session.apply(hand(99, 3)).expect("hand over");
    assert_eq!(capital(&session), Some(39));
    let country = common::country(&session.graph().countries, 1);
    assert_eq!(country.capital_system, Some(137));
    session.undo().expect("undo").expect("an edit");
    let country = common::country(&session.graph().countries, 1);
    assert_eq!(country.capital_system, Some(99));
}

/// No country without colonies has a `capital` in a save the game wrote.
#[test]
fn an_empire_has_a_capital_while_it_has_colonies() {
    let mut session = open();
    session.apply(hand(311, 1)).expect("hand over");
    let country = country_text(&session, 16_777_227);
    assert!(!country.contains("\n\t\tcapital="), "{country}");
    let empire = |session: &Session| {
        let country = common::country(&session.graph().countries, 16_777_227);
        (country.capital_system, country.colony_count)
    };
    assert_eq!(empire(&session), (None, 0));
    session.apply(hand(718, 16_777_227)).expect("hand over");
    assert_eq!(empire(&session), (Some(718), 1));
    session.undo().expect("undo").expect("an edit");
    session.apply(hand(311, 16_777_227)).expect("hand back");
    assert_eq!(empire(&session), (Some(311), 1));
    let back = country_text(&session, 16_777_227);
    let lines = |text: &str| -> Vec<String> {
        let at = text.find("\n\t\tcapital=").expect("a capital");
        text[at..].lines().take(3).map(str::to_owned).collect()
    };
    assert_eq!(lines(&back), lines(&country_text(&open(), 16_777_227)));
    for _ in 0..2 {
        session.undo().expect("undo").expect("an edit");
    }
    assert_eq!(empire(&session), (Some(311), 1));
}

/// Another country's colony, station and queues in the system stay as they are.
#[test]
fn a_pre_ftl_world_stays_its_own_countrys() {
    let case = &CASES[6];
    let mut session = case.session();
    let planet = planet_text(&session, 58);
    let country = country_text(&session, 50);
    session.apply(case.op()).expect("hand over");
    assert_eq!(planet_text(&session, 58), planet);
    assert_eq!(country_text(&session, 50), country);
}

/// The 4.4 sample with colony 39 on planet 217 occupied by country 3.
fn occupied() -> Session {
    open_edited(|gamestate| {
        let planet = block(gamestate, &["planets", "planet", "217"]);
        let queue = value(planet, 3, "build_queue").expect("its queue");
        let taken = planet.replace("\t\t\tcontroller=1\n", "\t\t\tcontroller=3\n");
        let planet = planet.to_owned();
        replace_once(gamestate, &planet, &taken);
        let path = ["construction", "queue_mgr", "queues", &queue.to_string()];
        let entry = format!("\n\t\t\t{queue}=\n\t\t\t{{\n{}", block(gamestate, &path));
        let taken = entry.replace("owner=1\n", "owner=3\n\t\t\t\tdisabled=yes\n");
        assert_ne!(taken, entry);
        replace_once(gamestate, &entry, &taken);
        for (key, id) in [
            ("controlled_colonies", "39 "),
            ("controlled_planets", "217 "),
        ] {
            let list = format!("\t\t{key}=\n\t\t{{\n\t\t\t");
            insert_after(gamestate, &["\ncountry=\n", "\n\t3=\n\t{\n", &list], id);
        }
    })
}

#[test]
fn an_occupied_colony_goes_to_the_receiver_whole() {
    for (receiver, others) in [(3, vec![]), (15, vec![3])] {
        let mut session = warm(occupied());
        let armies = text(&session).matches("\n\t\towner=3\n").count();
        round_trip_step(&mut session, "an occupied colony", hand(137, receiver));
        assert_fresh(&session, "an occupied colony");
        let after = text(&session);
        let planet = block(&after, &["planets", "planet", "217"]);
        assert_eq!(value(planet, 3, "owner"), Some(receiver));
        assert_eq!(value(planet, 3, "controller"), Some(receiver));
        let queue = value(planet, 3, "build_queue")
            .expect("its queue")
            .to_string();
        let queue = block(&after, &["construction", "queue_mgr", "queues", &queue]);
        assert_eq!(value(queue, 4, "owner"), Some(receiver));
        assert!(!queue.contains("disabled"), "{queue}");
        let held = |country, key, id| {
            let ids = listed(&session, country, key);
            ids.into_iter().filter(|&i| i == id).count()
        };
        for (key, id) in [
            ("owned_planets", 39),
            ("controlled_colonies", 39),
            ("controlled_planets", 217),
        ] {
            assert_eq!(held(receiver, key, id), 1, "{key} of {receiver}");
            for &other in others.iter().chain(&[1]) {
                assert_eq!(held(other, key, id), 0, "{key} of {other}");
            }
        }
        if receiver != 3 {
            assert_eq!(after.matches("\n\t\towner=3\n").count(), armies);
        }
    }
}

#[test]
fn a_handover_that_cannot_be_written_is_refused() {
    let unowned = |session: &Session| {
        let mut systems: Vec<_> = session.graph().systems.values().collect();
        systems.sort_unstable_by_key(|system| system.id);
        let free = systems.into_iter().find(|system| system.owner.is_none());
        free.expect("an unowned system").id
    };
    let mut session = open();
    let free = unowned(&session);
    assert_refusals(
        &mut session,
        [
            (hand(9999, 1), "system 9999 does not exist"),
            (hand(718, 9999), "country 9999 does not exist"),
            (
                hand(free, 1),
                &format!("system {free} cannot change hands: no empire has a starbase in it"),
            ),
            (hand(718, 3), "Roschon #718 is already empire #3's"),
        ],
    );
    assert_refusals(
        &mut common::open_3_4(),
        [(
            hand(0, 1),
            "this edit needs a save from Stellaris 4.0 or later, not Cepheus v3.4.5",
        )],
    );
}

/// The snapshot shows the fields; this says that nothing else of the save moved.
#[test]
fn nothing_else_is_written() {
    let mut session = open();
    let before = text(&session);
    let result: OpResult = session.apply(hand(718, 1)).expect("hand over");
    let after = text(&session);
    assert_eq!(result.touched, [718]);
    for section in [
        "sectors",
        "megastructures",
        "fleet",
        "ships",
        "starbase_mgr",
    ] {
        assert_eq!(block(&before, &[section]), block(&after, &[section]));
    }
}
