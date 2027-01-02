//! Deleting a save planet and removing a colony, on the 4.5 and the 4.4 sample: each
//! edit's diff and the rows it writes over, the planet page and the details after a save and
//! reopen, and byte-exact undo.

use std::collections::{BTreeMap, BTreeSet};

use sgf_core::entity::get_planet_page;
use sgf_core::entity::views::EntityKind;
use sgf_core::ops::Op;
use sgf_core::scan::{self, Value};
use sgf_core::session::{OpResult, Session};

use similar::{Algorithm, TextDiff};

use crate::common;
use common::diff::{round_trip, unified_diff};
use common::edit::{insert_after, open_4_5_edited};
use common::references::assert_consistent;
use common::{SAMPLE_4_6_LATE, current, entity_text, from_text, holds, open, open_4_5};

pub(crate) fn delete(planet: u32) -> Op {
    Op::DeleteBody { body: planet }
}

pub(crate) fn remove_colony(planet: u32) -> Op {
    Op::RemoveColony { body: planet }
}

/// The tables an edit writes over rows of: each one's name and the sections down to its rows.
const TABLES: [(&str, &[&str]); 18] = [
    ("System", &["galactic_object"]),
    ("Planet", &["planets", "planet"]),
    ("Country", &["country"]),
    ("Colony", &["colony"]),
    ("PopGroup", &["pop_groups"]),
    ("PopJob", &["pop_jobs"]),
    ("District", &["districts"]),
    ("Zone", &["zones"]),
    ("Building", &["buildings"]),
    ("Army", &["army"]),
    ("Starbase", &["starbase_mgr", "starbases"]),
    ("Fleet", &["fleet"]),
    ("Ship", &["ships"]),
    (
        "ConstructionQueue",
        &["construction", "queue_mgr", "queues"],
    ),
    ("ConstructionItem", &["construction", "item_mgr", "items"]),
    ("Megastructure", &["megastructures"]),
    ("Leader", &["leaders"]),
    ("FleetTemplate", &["fleet_template"]),
];

/// The rows under `path` in `text`, by id.
pub(crate) fn rows<'a>(text: &'a [u8], path: &[&str]) -> BTreeMap<u64, &'a [u8]> {
    let (list, outer) = path.split_last().expect("a path");
    let mut index = scan::scan(text).expect("scan");
    for key in outer {
        let Value::Block { open, close } = index.section(key).expect("the section").value else {
            panic!("{key} is no block");
        };
        index = scan::scan_range(text, open + 1..close).expect("scan");
    }
    let rows = index.entities(list).iter();
    rows.map(|row| (row.id, row.stmt.slice(text))).collect()
}

/// The ids of the rows the session's edits wrote over, a line for each table.
fn rewritten_rows(session: &Session) -> String {
    let edited = current(session);
    let mut out = String::new();
    for (table, path) in TABLES {
        let after = rows(&edited, path);
        let ids: Vec<String> = rows(session.doc().original(), path)
            .into_iter()
            .filter(|(id, row)| after.get(id) != Some(row))
            .map(|(id, _)| id.to_string())
            .collect();
        if !ids.is_empty() {
            out.push_str(&format!("\n  {table}: {}", ids.join(" ")));
        }
    }
    out.push('\n');
    out
}

/// The description, the rows the edit wrote over, and the diff: `whole`, or else without the
/// hunks that only write tombstones.
pub(crate) fn footprint(session: &Session, result: &OpResult, whole: bool) -> String {
    let diff = match whole {
        true => unified_diff(session, None),
        false => rewrites(session),
    };
    format!(
        "{}\ndetails stale: {:?}\n{}{diff}",
        result.entry.description,
        result.details_stale,
        rewritten_rows(session)
    )
}

/// The hunks of the session's diff that write more than tombstones: the lists and keys the
/// op rewrote, without the entries it only replaced with `<id>=none`.
fn rewrites(session: &Session) -> String {
    let original = String::from_utf8_lossy(session.doc().original()).into_owned();
    let edited = String::from_utf8_lossy(&current(session)).into_owned();
    let diff = TextDiff::configure()
        .algorithm(Algorithm::Patience)
        .diff_lines(&original, &edited);
    let mut out = String::new();
    for hunk in diff.unified_diff().context_radius(2).iter_hunks() {
        let text = hunk.to_string();
        let mut added = text.lines().skip(1).filter(|line| line.starts_with('+'));
        let tombstones_only = added.clone().next().is_some()
            && added.all(|line| line.trim_start_matches('+').trim().ends_with("=none"));
        if !tombstones_only {
            out.push_str(&text);
        }
    }
    out
}

/// The 4.4 sample with planet 217, colony 39 of country 1, controlled by country 3, whose
/// `controlled_planets` lists it.
fn open_occupied() -> Session {
    common::open_edited(|text| {
        let planets = text
            .find(
                "
planets=",
            )
            .expect("planets");
        let entry = planets
            + text[planets..]
                .find(
                    "
		217=
		{",
                )
                .expect("planet 217");
        let owned = "			controller=1
";
        let at = entry + text[entry..].find(owned).expect("its controller");
        text.replace_range(
            at..at + owned.len(),
            "			controller=3
",
        );
        let countries = text
            .find(
                "
country=",
            )
            .expect("countries");
        let three = countries
            + text[countries..]
                .find(
                    "
	3=
	{",
                )
                .expect("country 3");
        let list = "		controlled_planets=
		{
			";
        let at = three + text[three..].find(list).expect("its planets") + list.len();
        text.insert_str(at, "217 ");
    })
}

/// One edit on a sample: its snapshot's name, the session, the op, the system the planet
/// is in, and whether its snapshot keeps the whole diff.
struct Case {
    name: &'static str,
    session: fn() -> Session,
    op: Op,
    system: u32,
    whole: bool,
}

fn cases() -> Vec<Case> {
    vec![
        // A gas giant with two moons, unowned: all three go.
        Case {
            name: "delete_a_planet_with_moons_4_5",
            session: open_4_5,
            op: delete(99),
            system: 140,
            whole: true,
        },
        // A moon alone: it leaves its planet's `moons`, which goes with it.
        Case {
            name: "delete_a_lone_moon_4_5",
            session: open_4_5,
            op: delete(23),
            system: 463,
            whole: true,
        },
        Case {
            name: "delete_a_planet_with_moons_4_4",
            session: open,
            op: delete(81),
            system: 192,
            whole: true,
        },
        Case {
            name: "delete_a_lone_moon_4_4",
            session: open,
            op: delete(12),
            system: 217,
            whole: true,
        },
        // A fallen empire's colony without a starbase at it.
        Case {
            name: "remove_a_colony_4_5",
            session: open_4_5,
            op: remove_colony(517),
            system: 174,
            whole: false,
        },
        // An empire's second colony, a year in.
        Case {
            name: "remove_a_colony_4_4",
            session: open,
            op: remove_colony(217),
            system: 137,
            whole: false,
        },
        // The capital of country 16777222 and its species' home planet.
        Case {
            name: "remove_a_capital_colony_4_5",
            session: open_4_5,
            op: remove_colony(77),
            system: 564,
            whole: false,
        },
        // A capital and home planet deleted with its colony.
        Case {
            name: "delete_a_capital_4_4",
            session: open,
            op: delete(96),
            system: 537,
            whole: false,
        },
        // A home planet with no colony on it.
        Case {
            name: "delete_a_home_planet_4_5",
            session: open_4_5,
            op: delete(726),
            system: 18,
            whole: true,
        },
        // An army building at the colony: the item stays in the queue, which loses its owner.
        Case {
            name: "remove_a_colony_under_construction_4_5",
            session: open_4_5,
            op: remove_colony(385),
            system: 513,
            whole: false,
        },
        // Colony 39 of country 1, occupied by country 3, which lists the planet too.
        Case {
            name: "remove_an_occupied_colony_4_4",
            session: open_occupied,
            op: remove_colony(217),
            system: 137,
            whole: false,
        },
        Case {
            name: "delete_a_habitat_4_5",
            session: open_4_5,
            op: delete(6268),
            system: 596,
            whole: true,
        },
        // A fallen empire's colony whose `orbital_defence` is the system's own citadel, which
        // stays: the planet only loses the key.
        Case {
            name: "remove_a_colony_at_the_system_starbase_4_5",
            session: open_4_5,
            op: remove_colony(318),
            system: 400,
            whole: false,
        },
        // A moon of the player's capital with a mining station, which goes with it.
        Case {
            name: "delete_a_moon_with_a_station_4_5",
            session: open_4_5,
            op: delete(8),
            system: 169,
            whole: true,
        },
        // A planet with an anomaly waiting on it: the key goes with the tombstone.
        Case {
            name: "delete_a_planet_with_an_anomaly_4_5",
            session: open_4_5,
            op: delete(1159),
            system: 62,
            whole: false,
        },
        // Moon 185's anomaly, which country 16777221 has found: the moon leaves its list,
        // and planet 182 stays in it.
        Case {
            name: "delete_a_moon_with_a_found_anomaly_4_5",
            session: open_4_5,
            op: delete(185),
            system: 496,
            whole: false,
        },
        // A planet a `saved_event_target` names, which is left for the game.
        Case {
            name: "delete_an_event_target_4_5",
            session: open_4_5,
            op: delete(4913),
            system: 448,
            whole: false,
        },
        // Site 0, Lost Moments, on an unowned planet: its entry goes too.
        Case {
            name: "delete_a_planet_with_a_dig_site_4_5",
            session: open_4_5,
            op: delete(703),
            system: 12,
            whole: true,
        },
        Case {
            name: "delete_a_colonised_planet_4_5",
            session: open_4_5,
            op: delete(528),
            system: 177,
            whole: false,
        },
        Case {
            name: "delete_a_colonised_planet_4_4",
            session: open,
            op: delete(247),
            system: 237,
            whole: false,
        },
    ]
}

#[test]
fn each_edit_is_written_as_the_game_writes_it() {
    for case in cases() {
        let mut session = (case.session)();
        let result = session.apply(case.op.clone()).expect(case.name);
        assert_eq!(result.details_stale, [case.system], "{}", case.name);
        assert!(!result.reclassifies, "{}", case.name);
        common::snapshot(case.name, &footprint(&session, &result, case.whole));
    }
}

/// The cases whose edit is an `examples` op on the same sample, which the every-op sweeps in
/// `ops_history` undo already.
const SWEPT: [&str; 2] = ["delete_a_lone_moon_4_4", "remove_a_colony_4_4"];

fn unswept() -> impl Iterator<Item = Case> {
    cases()
        .into_iter()
        .filter(|case| !SWEPT.contains(&case.name))
}

#[test]
fn undo_puts_back_every_byte() {
    for case in unswept() {
        let mut session = (case.session)();
        session.apply(case.op.clone()).expect("apply");
        assert_consistent(&session, &format!("{:?}", case.op));
        round_trip((case.session)(), case.op);
    }
}

#[test]
fn undo_writes_back_every_entity_a_deletion_took() {
    for case in unswept() {
        let mut session = (case.session)();
        let before = current(&session);
        session.apply(case.op.clone()).expect(case.name);
        let edited = current(&session);
        session.undo().expect(case.name).expect("the deletion");
        assert!(holds(&session, &before), "{}", case.name);
        session.redo().expect(case.name).expect("the deletion");
        assert!(holds(&session, &edited), "{}: redo", case.name);
    }
}

#[test]
fn a_saved_edit_reopens_on_the_planet_page_and_in_the_details() {
    for case in cases() {
        let mut session = (case.session)();
        let result = session.apply(case.op.clone()).expect(case.name);
        let reopened = common::reopened(&mut session);
        let listed: Vec<u32> = common::planets(&reopened, case.system)
            .iter()
            .map(|p| p.id)
            .collect();
        match case.op {
            Op::DeleteBody { body: planet } => {
                assert!(
                    get_planet_page(reopened.doc(), planet).is_err(),
                    "{}",
                    case.name
                );
                assert!(!listed.contains(&planet), "{}", case.name);
                assert!(!common::planet_ids(&reopened, case.system).contains(&planet));
            }
            Op::RemoveColony { body: planet } => {
                let page = get_planet_page(reopened.doc(), planet).expect(case.name);
                assert_eq!(page.colony, None, "{}", case.name);
                assert_eq!(page.owner, None, "{}", case.name);
                assert_eq!(page.controller, None, "{}", case.name);
                assert!(listed.contains(&planet), "{}", case.name);
            }
            _ => unreachable!(),
        }
        assert!(!result.entry.description.to_string().is_empty());
    }
}

/// Planet 449 of system 409 on the 4.5 sample holds colony 16, and its moon 450 colony 17:
/// the system's only colonies.
#[test]
fn the_last_colonies_of_a_system_take_its_list() {
    let mut session = open_4_5();
    let result = session.apply(delete(449)).expect("delete");
    assert_eq!(
        result.entry.description.to_string(),
        "Deleted planet The Core #449 and its moon, with 2 colonies"
    );
    let system = entity_text(&session, EntityKind::System, 409);
    assert!(!system.contains("colonies="), "{system}");
    round_trip(open_4_5(), delete(449));
}

/// The 4.5 sample with uncolonised planet 446 of system 409 controlled by country 11, which
/// lists it first in its `controlled_planets`.
fn controlled() -> Session {
    open_4_5_edited(|text| {
        insert_after(
            text,
            &["\nplanets=\n{\n", "\n\t\t446=\n\t\t{\n"],
            "\t\t\tcontroller=11\n",
        );
        insert_after(
            text,
            &[
                "\ncountry=\n{\n",
                "\n\t11=\n\t{\n",
                "\t\tcontrolled_planets=\n\t\t{\n\t\t\t",
            ],
            "446 ",
        );
    })
}

/// Country 11's `controlled_planets` as it stands.
fn controlled_planets(session: &Session) -> String {
    let country = entity_text(session, EntityKind::Country, 11);
    let start = country.find("controlled_planets=").expect("the list");
    let end = start + country[start..].find('}').expect("its end");
    country[start..end].to_owned()
}

#[test]
fn a_controlled_body_with_no_station_leaves_its_controllers_list() {
    let mut session = controlled();
    assert!(controlled_planets(&session).contains("\t446 "));
    session.apply(delete(446)).expect("delete");
    let list = controlled_planets(&session);
    assert!(!list.contains("446 "), "{list}");
    round_trip(controlled(), delete(446));
}

/// The pop groups that name colony 46 of the 4.6 late sample, by id.
fn groups_of_46(text: &[u8]) -> BTreeMap<u64, &[u8]> {
    let mut groups = rows(text, &["pop_groups"]);
    groups.retain(|_, row| String::from_utf8_lossy(row).contains("\n\t\tplanet=46\n"));
    groups
}

/// Moon 788 of the 4.6 late sample holds colony 46, which lists the four of its pop groups that
/// have pops and not the four of size 0.
#[test]
fn a_colony_takes_the_empty_pop_groups_it_does_not_list() {
    let sample = || Session::open(SAMPLE_4_6_LATE).expect("open 4.6-late");
    let system = Op::DeleteSystem { system: 34 };
    for op in [remove_colony(788), delete(788), system] {
        let mut session = sample();
        let original = current(&session);
        let groups = groups_of_46(&original);
        let listed = [16777314, 268435543, 301990298, 570425407];
        let emptied = [1140851039, 3019899145, 3489661184, 3909091681];
        let named = BTreeSet::from_iter(listed.into_iter().chain(emptied));
        assert!(groups.keys().eq(&named));

        session.apply(op.clone()).expect("apply");
        let edited = current(&session);
        assert_eq!(groups_of_46(&edited), BTreeMap::new(), "{op:?}");
        let after = rows(&edited, &["pop_groups"]);
        for (id, row) in rows(&original, &["pop_groups"]) {
            let dead = format!("{id}=none");
            let gone = groups.contains_key(&id);
            // A system takes its other colonies' groups too.
            if gone || !matches!(op, Op::DeleteSystem { .. }) {
                let expected = if gone { dead.as_bytes() } else { row };
                assert_eq!(after[&id], expected, "{op:?}: {id}");
            }
        }
        assert_consistent(&session, &format!("{op:?}"));
        round_trip(sample(), op);
    }
}

#[test]
fn a_pop_group_with_pops_that_its_colony_does_not_list_stays() {
    let sample = Session::open(SAMPLE_4_6_LATE).expect("open 4.6-late");
    let mut text = String::from_utf8(sample.doc().original().to_vec()).expect("utf-8");
    let group = text.find("\n\t3909091681=\n\t{\n").expect("the group");
    let size = group + text[group..].find("\t\tsize=0\n").expect("its size");
    text.replace_range(size..size + 9, "\t\tsize=5\n");
    let mut session = from_text(text, sample.doc().meta().to_vec());
    session.apply(remove_colony(788)).expect("apply");
    let edited = current(&session);
    assert!(groups_of_46(&edited).keys().eq(&[3909091681]));
}
