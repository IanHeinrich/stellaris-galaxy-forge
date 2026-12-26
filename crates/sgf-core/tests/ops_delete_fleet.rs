//! Deleting a save's fleet with what goes with it, and undoing it byte for byte.

use std::collections::BTreeSet;

use sgf_core::entity::{EntityAddr, EntityKind, get_entity, get_entity_source};
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::views::SgfError;

use crate::common;
use crate::ops_delete_system::{TWO_STARBASES, delete, open_4_6_edited};
use crate::ops_move_fleet::{
    AMOEBAS, ARMADA, DRAKE, HOME, IDLE_RIFT, NEXT_DOOR, OLD, OUTPOST, at_work, go,
};
use common::diff::{consistent_step, plain_report, round_trip, snapshot_step};
use common::edit::{insert_after, planet_text, system_text};
use common::{assert_refusals, current, holds, open_3_4, open_4_5, open_4_6};

/// The Elderly Tiyanki.
const TIYANKI: u32 = 191;
/// The mining station of planet 10.
const STATION: u32 = 299;
/// A ship of [`ARMADA`].
const SHIP: u32 = 3;
/// The 4.5 sample's transport 2281, carrying army 378, whose general is leader 74.
const TRANSPORT: u32 = 521;
/// An arkship of the 4.5 sample that is no capital: ship 2010 and starbase 55 in system 239,
/// with colony 28 aboard.
const ARKSHIP: u32 = 331;

fn delete_fleet(fleet: u32) -> Op {
    Op::DeleteFleet { fleet }
}

#[test]
fn a_fleet_goes_with_what_is_aboard() {
    for (name, mut session, fleet) in [
        ("guardian", open_4_6(), TIYANKI),
        ("pack", open_4_6(), AMOEBAS),
        ("empire", open_4_6(), ARMADA),
        ("transport", open_4_5(), TRANSPORT),
    ] {
        round_trip(session.clone(), delete_fleet(fleet));
        snapshot_step(&mut session, name, delete_fleet(fleet));
    }
}

/// The 4.4 sample's fleet 557, missing in action, is gone to its page once it is deleted, and an
/// undo brings it back. Each step names it as touched, so the page is read again.
#[test]
fn a_deleted_fleet_is_not_found() {
    let mut session = common::open();
    let fleet = EntityAddr::new(EntityKind::Fleet, 557);
    let page = |session: &Session| get_entity(session.doc(), fleet, &[]).map_err(SgfError::from);
    let gone = |session: &Session| {
        let refusal = page(session).expect_err("no page");
        assert_eq!(
            serde_json::to_value(&refusal).unwrap(),
            serde_json::json!({
                "kind": "not_found",
                "message": {
                    "key": "errors.not_found",
                    "args": { "what": { "key": "core.entity.fleet", "args": { "id": "557" } } }
                }
            })
        );
        let source = get_entity_source(session.doc(), fleet).expect("its statement");
        assert_eq!(source.text.trim(), "557=none");
    };
    assert!(page(&session).is_ok());

    let step = session.apply(delete_fleet(557)).expect("delete");
    assert!(session.edit_result(step).touched_entities.contains(&fleet));
    gone(&session);

    let step = session.undo().expect("undo").expect("a step");
    assert!(session.edit_result(step).touched_entities.contains(&fleet));
    assert!(page(&session).is_ok());

    let step = session.redo().expect("redo").expect("a step");
    assert!(session.edit_result(step).touched_entities.contains(&fleet));
    gone(&session);
}

/// The key paths, ids in them left out, under which `text` holds `id`: as a value, or in a
/// list.
fn paths_naming(text: &str, id: u32) -> BTreeSet<String> {
    let id = id.to_string();
    let mut stack: Vec<&str> = Vec::new();
    let mut paths = BTreeSet::new();
    for line in text.lines() {
        if matches!(line.trim(), "" | "{" | "}") {
            continue;
        }
        let depth = line.bytes().take_while(|&b| b == b'\t').count();
        let (key, value) = line.trim().split_once('=').unwrap_or(("", line.trim()));
        let named = match key {
            "" => value.split(' ').any(|word| word == id),
            _ => value == id,
        };
        // A line of a biography.
        if depth == 0 && key.is_empty() {
            continue;
        }
        if named {
            let path = stack.iter().take(depth).copied().chain([key]);
            let path = path.filter(|key| !key.is_empty() && key.parse::<u32>().is_err());
            paths.insert(path.collect::<Vec<_>>().join("."));
        }
        stack.truncate(depth);
        stack.push(key);
    }
    paths
}

/// The paths of `text` naming `id` whose key holds a word of `words`.
fn naming(text: &str, id: u32, words: &[&str]) -> Vec<String> {
    let mut paths = paths_naming(text, id);
    paths.retain(|path| {
        let key = path.rsplit('.').next().unwrap_or_default();
        words.iter().any(|word| key.contains(word))
    });
    paths.into_iter().collect()
}

/// An arkship's colony goes with it, with its pops, jobs, districts and buildings.
#[test]
fn an_arkships_colony_goes_with_it() {
    let mut session = open_4_5();
    let result = snapshot_step(&mut session, "arkship", delete_fleet(ARKSHIP));
    assert_eq!(
        result.entry.description.to_string(),
        "Deleted fleet #331, with 1 starbase, 1 colony and 1 leader"
    );
}

/// Nothing names what went but what is the game's to clear.
#[test]
fn nothing_names_what_went() {
    // Another empire's fleet in sensor range stays in its list, and the other paths left are
    // of a fleet template and a ship design with the same id.
    let sensed = "country.sensor_range_fleets";
    let template = [
        "country.fleet_template_manager.fleet_template",
        sensed,
        "fleet.fleet_template",
    ];
    for (mut session, fleet, rows) in [
        (
            open_4_6(),
            ARMADA,
            vec![
                (ARMADA, ["fleet", "station"], template.to_vec()),
                (SHIP, ["ships", "station"], vec![]),
                (67_108_889, ["leader", "council"], vec![]),
            ],
        ),
        (
            open_4_5(),
            TRANSPORT,
            vec![
                (TRANSPORT, ["fleet", "station"], vec![sensed]),
                (
                    2281,
                    ["ship", "station"],
                    vec!["country.ship_design_collection.ship_design"],
                ),
                (378, ["army", "armies"], vec![]),
                (74, ["leader", "council"], vec![]),
            ],
        ),
        (
            open_4_5(),
            ARKSHIP,
            vec![
                // Planet 28, which the arkship's empire controls too.
                (
                    28,
                    ["colon", "planets"],
                    vec![
                        "country.controlled_planets",
                        "country.pops_ethics_on_colonies.colony.colony",
                    ],
                ),
                (
                    2010,
                    ["ship", "presence"],
                    vec!["country.ship_design_collection.ship_design"],
                ),
            ],
        ),
    ] {
        let before = common::text(&session);
        session.apply(delete_fleet(fleet)).expect("delete");
        let after = common::text(&session);
        for (id, words, left) in rows {
            assert!(naming(&before, id, &words).len() > left.len(), "{id}");
            assert_eq!(naming(&after, id, &words), left, "{id}");
        }
    }
}

/// A starbase goes with its fleet, in a system with no colony and in one with one.
#[test]
fn a_starbases_fleet_takes_the_starbase() {
    for (name, fleet) in [("outpost", OUTPOST), ("colonised_system", 25)] {
        let mut session = open_4_6();
        let result = consistent_step(&mut session, name, delete_fleet(fleet));
        common::snapshot(name, &plain_report(&session, &result));
    }
}

/// The starbases system `system` lists, with the owner it had before.
fn starbases(session: &Session, system: u32) -> (String, Option<String>) {
    let text = system_text(session, system);
    let at = text.find("\t\tstarbases=\n").expect("starbases");
    let list = text[at..].lines().nth(2).expect("the ids").trim();
    let owner = text
        .lines()
        .find_map(|line| line.strip_prefix("\t\tprevious_owner="));
    (list.to_owned(), owner.map(str::to_owned))
}

/// The first place of a system's list is its owner's: only that starbase leaves the null id
/// there and the owner the system had.
#[test]
fn a_system_of_two_starbases_loses_either() {
    let before = |list: &str| (list.to_owned(), None);
    let after = |list: &str| (list.to_owned(), Some("251658242".to_owned()));
    let mut session = open_4_6();
    assert_eq!(starbases(&session, TWO_STARBASES), before("6 5"));
    consistent_step(&mut session, "starbase", delete_fleet(17));
    assert_eq!(starbases(&session, TWO_STARBASES), before("6"));
    consistent_step(&mut session, "starbase", delete_fleet(18));
    assert_eq!(starbases(&session, TWO_STARBASES), after("4294967295"));
    let mut session = open_4_6();
    consistent_step(&mut session, "starbase", delete_fleet(18));
    assert_eq!(starbases(&session, TWO_STARBASES), after("4294967295 5"));
    consistent_step(&mut session, "starbase", delete_fleet(17));
    assert_eq!(starbases(&session, TWO_STARBASES), after("4294967295"));
}

/// System 169 of the 4.5 sample is in its owner's sector, which goes on listing it.
#[test]
fn a_system_without_its_starbase_has_no_owner() {
    let mut session = open_4_5();
    let held = |session: &Session| {
        let graph = session.graph();
        let country = common::country(&graph.countries, 0);
        (graph.systems[&169].owner, country.system_count)
    };
    let (owner, count) = held(&session);
    assert_eq!(owner, Some(0));
    session.apply(delete_fleet(0)).expect("the starbase");
    assert_eq!(held(&session), (None, count - 1));
    session.undo().expect("undo").expect("an edit");
    assert_eq!(held(&session), (Some(0), count));
}

/// A starbase whose fleet stands elsewhere leaves its own system's list.
#[test]
fn a_moved_starbase_goes_too() {
    let mut session = open_4_6();
    consistent_step(&mut session, "moved", go(OUTPOST, 465, (40.0, 0.0), None));
    consistent_step(&mut session, "starbase", delete_fleet(OUTPOST));
    assert_eq!(starbases(&session, 402).0, "4294967295");
    assert!(!planet_text(&session, 82).contains("orbital_defence="));
}

/// A mining station's planet loses its station and its controller.
#[test]
fn a_station_leaves_its_planet() {
    let mut session = open_4_6();
    snapshot_step(&mut session, "station", delete_fleet(299));
    assert!(!planet_text(&session, 10).contains("shipclass_orbital_station="));
}

/// An astral rift's research station leaves the rift with no station and no owner.
#[test]
fn a_station_leaves_its_rift() {
    let mut session = open_4_6_edited(|text| {
        let row = "\t\t0=\n\t\t{\n\t\t\towner=0\n\t\t\tshipclass_orbital_station=299\n\t\t}\n";
        insert_after(text, &["\nastral_rifts=\n{\n", "\trifts=\n\t{\n"], row);
    });
    consistent_step(&mut session, "rift", delete_fleet(299));
    let left = "\t\t0=\n\t\t{\n\t\t\towner=4294967295\n\t\t\tshipclass_orbital_station=4294967295\n\t\t}\n";
    assert!(common::text(&session).contains(left));
}

/// The waylines of a waystation end with it, and come back when it does.
#[test]
fn a_waystations_waylines_end_with_it() {
    let mut session = open_4_6_edited(|text| {
        insert_after(
            text,
            &["\nwaystation_networks=\n{\n"],
            "\t0=\n\t{\n\t\twaystations=\n\t\t{\n\t\t\t3 45 \n\t\t}\n\t}\n",
        );
    });
    let stations = |session: &Session| {
        let graph = session.graph();
        (graph.waystations.len(), graph.waylines.len())
    };
    assert_eq!(stations(&session), (2, 1));
    let result = session.apply(delete_fleet(OUTPOST)).expect("delete");
    let delta = session.edit_result(result).delta;
    assert_eq!(delta.waylines, Some(vec![]));
    assert_eq!(stations(&session), (1, 0));
    let undone = session.undo().expect("undo").expect("an op");
    let delta = session.edit_result(undone).delta;
    assert_eq!(delta.waylines.map(|lines| lines.len()), Some(1));
    assert_eq!(stations(&session), (2, 1));
}

#[test]
fn it_leaves_its_dig_site_and_its_rift() {
    let mut session = at_work(ARMADA);
    consistent_step(&mut session, "sites", delete_fleet(ARMADA));
    let text = common::text(&session);
    assert!(!text.contains("excavator_fleet=3\n"));
    assert!(text.contains(IDLE_RIFT));
}

/// Its system, its owner and its owner's other fleets go on taking edits.
#[test]
fn what_is_left_can_be_edited() {
    let mut session = open_4_6();
    let opened = current(&session);
    for (label, op) in [
        ("armada", delete_fleet(ARMADA)),
        ("science ship", delete_fleet(1)),
        ("a fleet comes", go(DRAKE, HOME, (60.0, 0.0), None)),
        ("and goes", delete_fleet(DRAKE)),
        ("a pack", delete_fleet(130)),
        ("its system", delete(12)),
    ] {
        consistent_step(&mut session, label, op);
    }
    assert_refusals(
        &mut session,
        [
            (delete_fleet(ARMADA), "There's no fleet 3."),
            (go(ARMADA, HOME, (0.0, 0.0), None), "There's no fleet 3."),
        ],
    );
    while session.undo().expect("undo").is_some() {}
    assert_eq!(current(&session), opened);
}

#[test]
fn refusals() {
    let mut session = open_4_6();
    assert_refusals(
        &mut session,
        [
            (delete_fleet(9_999), "There's no fleet 9999."),
            (
                delete_fleet(4),
                "Can't delete Immutharan planet #4, because it holds an empire's capital.",
            ),
        ],
    );
    assert_refusals(&mut open_3_4(), [(delete_fleet(0), OLD)]);
}

/// Every seventh fleet of the sample goes and comes back, and the bytes with it.
#[test]
fn any_fleet_goes() {
    let mut session = open_4_6();
    let opened = current(&session);
    let text = String::from_utf8(opened.clone()).expect("utf-8");
    let fleets = &text[text.find("\nfleet=\n{\n").expect("the fleets")..];
    let fleets = &fleets[..fleets.find("\n}\n").expect("their end")];
    let ids = fleets.lines().filter_map(|line| {
        line.strip_prefix('\t')?
            .strip_suffix('=')?
            .parse::<u32>()
            .ok()
    });
    for fleet in ids.step_by(7).filter(|&fleet| fleet != 4) {
        session
            .apply(delete_fleet(fleet))
            .unwrap_or_else(|e| panic!("{fleet}: {e}"));
        session.undo().expect("undo").expect("an op");
        assert!(holds(&session, &opened), "{fleet}");
    }
}

/// A mining station moved away goes with the body it is the station of, and the system it
/// stands in no longer lists it.
#[test]
fn a_moved_station_goes_with_its_body() {
    let mut session = open_4_6();
    consistent_step(
        &mut session,
        "moved",
        go(STATION, NEXT_DOOR, (40.0, 0.0), None),
    );
    consistent_step(&mut session, "body", Op::DeleteBody { body: 10 });
    assert!(common::text(&session).contains(&format!("\n\t{STATION}=none\n")));
}

/// A station and an outpost's starbase moved into a system go with it, and leave the planet
/// and the system they are the station and the starbase of.
#[test]
fn moved_stations_go_with_the_system_they_stand_in() {
    let mut session = open_4_6();
    for fleet in [STATION, OUTPOST] {
        consistent_step(&mut session, "moved", go(fleet, 12, (40.0, 0.0), None));
    }
    consistent_step(&mut session, "system", delete(12));
    assert!(!planet_text(&session, 10).contains("shipclass_orbital_station="));
    assert!(!planet_text(&session, 82).contains("orbital_defence="));
    assert_eq!(starbases(&session, 402).0, "4294967295");
}

/// An orbital ring's starbase moved away goes with the colony it is the ring of, and the
/// system it stands in no longer lists its fleet. No sample has a ring, so the starbase beside a
/// colonised planet stands in for one.
#[test]
fn a_moved_orbital_ring_goes_with_its_colony() {
    let mut session = open_4_6_edited(|text| {
        let at = text.find("\nstarbase_mgr=\n").expect("the starbases");
        let at = at + text[at..].find("\n\t\t13=\n").expect("starbase 13");
        let level = at + text[at..].find("starbase_level_").expect("its level");
        let end = level + text[level..].find('"').expect("its end");
        text.replace_range(level..end, "starbase_level_orbital_ring_tier_1");
        *text = text.replacen("\t\t\torbital_defence=25\n", "", 1);
        let planet = ["\nplanets=\n", "\n\t\t161=\n\t\t{\n"];
        insert_after(text, &planet, "\t\t\torbital_defence=25\n");
    });
    consistent_step(&mut session, "moved", go(25, 12, (40.0, 0.0), None));
    consistent_step(&mut session, "colony", Op::RemoveColony { body: 161 });
    assert!(common::text(&session).contains("\n\t25=none\n"));
}
