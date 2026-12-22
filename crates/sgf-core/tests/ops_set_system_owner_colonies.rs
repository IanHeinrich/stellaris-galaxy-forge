//! What a colony's leaders, its empire's capital and an occupation come to when its system is
//! handed to another empire.

use sgf_core::entity::views::EntityKind;
use sgf_core::session::Session;

use crate::common;
use crate::ops_set_system_owner::{assert_fresh, block, country_text, hand, listed, value};
use common::diff::consistent_step;
use common::edit::{insert_after, replace_once};
use common::{entity_text, open, open_edited, text, warm};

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
    consistent_step(&mut commanded(), "a commanded garrison", hand(718, 1));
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

/// The 4.4 sample with colony 39 on planet 217 occupied by country 3.
pub(crate) fn occupied() -> Session {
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
        consistent_step(&mut session, "an occupied colony", hand(137, receiver));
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
