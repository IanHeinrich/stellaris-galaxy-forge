//! What names an added planet, system or megastructure by its id, when the thing it names was
//! moved first, goes with something else, or stands in a system that takes a lower id: a later
//! add takes the id, and what still named it would then name the wrong thing.

use sgf_core::entity::EntityKind;
use sgf_core::ops::{
    ConstructionDeposit, ConstructionModifier, EventTargetOf, HabitatOrbital,
    MegastructureConstruction, ModifierHost, NewBody, Op, Parent, PrecursorStart, TimedModifier,
};
use sgf_core::session::Session;
use sgf_core::views::OrbitPlacement;

use crate::common;
use common::diff::consistent_step;
use common::edit::{ALARI, build_order, open_4_5_edited, order_build};
use common::edit::{planet_text, system_text};
use common::examples::precursors::{add_on, baol_start, remove_on, scoped_start, zroni_start};
use common::examples::{chors_ring, sol_habitat, sol_nexus};
use common::line_diff::line_diff;
use common::spec::{rerolled, small};
use common::{
    entity_text, free_spots, open, open_4_5, open_4_6, open_edited, planet_ids, planets, text,
};

/// A barren planet of the 4.6 sample with no moons and nothing on it, and its system.
const PLANET: u32 = 62;
const SYSTEM: u32 = 467;
/// Another system of the 4.6 sample.
const ELSEWHERE: u32 = 100;

fn apply(session: &mut Session, ops: impl IntoIterator<Item = Op>) {
    for op in ops {
        let sent = format!("{op:?}");
        (session.apply(op)).unwrap_or_else(|e| panic!("{sent}: {e}"));
    }
}

/// `session` with `ops` applied.
fn after(session: &Session, ops: impl IntoIterator<Item = Op>) -> Session {
    let mut session = session.clone();
    apply(&mut session, ops);
    session
}

#[track_caller]
fn assert_same(session: &Session, expected: &Session, what: &str) {
    let (held, wanted) = (text(session), text(expected));
    let diff = || line_diff(&wanted, &held, ("wanted", "held"));
    assert!(held == wanted, "{what}: {}", diff());
}

/// `sample` with `n` systems of one star and one planet added.
fn with_systems(mut session: Session, n: usize) -> Session {
    for (i, at) in free_spots(&session, n, 40.0).into_iter().enumerate() {
        let spec = small(&format!("Added_{i}"), at, Vec::new());
        apply(&mut session, [Op::AddSystemFromSpec { spec }]);
    }
    session
}

fn reroll(system: u32) -> Op {
    let spec = rerolled(small("Rerolled", (0.0, 0.0), Vec::new()));
    Op::ReplaceSystemFromSpec { system, spec }
}

fn delete(body: u32) -> Op {
    Op::DeleteBody { body }
}

fn remove(system: u32) -> Op {
    Op::RemoveSystem { system }
}

fn move_to(body: u32, to: u32) -> Op {
    Op::MoveBodyToSystem { body, to, at: None }
}

/// A barren body of `system`, a moon of `moon_of` or a planet, holding `deposits`.
fn barren(system: u32, moon_of: Option<u32>, deposits: &[&str]) -> Op {
    Op::AddBody {
        system,
        spec: NewBody {
            class: "pc_barren".to_owned(),
            size: 5,
            moon_of,
            deposits: deposits.iter().map(|&kind| kind.to_owned()).collect(),
            ..NewBody::default()
        },
        at: OrbitPlacement {
            radius: 12.0,
            angle: 30.0,
        },
    }
}

/// Edits that each leave something naming `body` of `system` by its id.
fn naming(system: u32, body: u32) -> Vec<(&'static str, Vec<Op>)> {
    let survey = Op::SetSurveyed {
        country: 0,
        body,
        surveyed: true,
    };
    vec![
        (
            "event target",
            vec![Op::AddEventTarget {
                name: "sgf_planet".to_owned(),
                target: EventTargetOf::Body { body },
            }],
        ),
        ("survey", vec![survey.clone()]),
        (
            "found anomaly",
            vec![
                survey,
                Op::AddAnomaly {
                    body,
                    category: "asteroid_uninhabitable_category".to_owned(),
                },
            ],
        ),
        (
            "dig site",
            vec![Op::AddDigSite {
                body,
                site_type: "site_lost_moments".to_owned(),
                difficulty: 1,
                days: None,
            }],
        ),
        (
            "deposit",
            vec![Op::AddDeposit {
                body,
                kind: "d_minerals_3".to_owned(),
            }],
        ),
        (
            "orbit line",
            vec![Op::AddOrbitalLine {
                system,
                orbit: 7.0,
                around: Some(body),
            }],
        ),
    ]
}

/// The ids of `system`'s bodies that `ops` add to `session`.
fn adds(session: &Session, system: u32, ops: &[Op]) -> (Session, Vec<u32>) {
    let held = planet_ids(session, system);
    let session = after(session, ops.iter().cloned());
    let mut added = planet_ids(&session, system);
    added.retain(|id| !held.contains(id));
    (session, added)
}

#[test]
fn what_names_an_added_moon_goes_with_the_planet_of_the_file_it_orbits() {
    let moon = [barren(SYSTEM, Some(PLANET), &[])];
    let (added, moons) = adds(&open_4_6(), SYSTEM, &moon);
    let ways = [delete(PLANET), Op::DeleteSystem { system: SYSTEM }];
    for goes in ways.clone() {
        let expected = after(&added, [goes.clone()]);
        for (what, edits) in naming(SYSTEM, moons[0]) {
            let mut session = after(&added, edits);
            consistent_step(&mut session, what, goes.clone());
            // A deleted system leaves its dig sites' tombstones.
            if (what, &goes) != ("dig site", &ways[1]) {
                assert_same(&session, &expected, &format!("{what}, {goes:?}"));
            }
        }
    }
}

/// A fleet parked at the moon stays where it stands, and one at the planet is the game's to move.
#[test]
fn a_fleet_leaves_the_orbit_of_an_added_moon_that_goes_with_its_planet() {
    let moon = [barren(ALARI, Some(4), &[])];
    let (added, moons) = adds(&open_4_5(), ALARI, &moon);
    let park = |body| Op::MoveFleet {
        fleet: 170,
        system: ALARI,
        at: (40.0, 0.0),
        body,
    };
    let mut session = after(&added, [park(Some(moons[0]))]);
    consistent_step(&mut session, "parked", delete(4));
    assert_same(&session, &after(&added, [park(None), delete(4)]), "parked");
}

#[test]
fn what_names_an_added_segment_goes_with_its_ring_world() {
    let ring = [chors_ring(Some(0))];
    let system = common::examples::CHORS_COMPASS;
    let (added, segments) = adds(&open_4_5(), system, &ring);
    let goes = Op::DeleteRingWorld {
        system,
        radius: None,
        rings: None,
    };
    let expected = after(&added, [goes.clone()]);
    let left = text(&expected);
    for segment in &segments {
        let holder = format!("\t\tdeposit_holder=\n\t\t{{\n\t\t\ttype=0\n\t\t\tid={segment}\n");
        assert!(!left.contains(&holder), "a deposit names #{segment}");
    }
    for (what, edits) in naming(system, segments[1]) {
        let mut session = after(&added, edits);
        consistent_step(&mut session, what, goes.clone());
        assert_same(&session, &expected, what);
    }
}

/// Fleet 1 of the 4.5 sample, under order to build at planet 14, which stands in the second of
/// three added systems.
#[test]
fn a_build_order_follows_its_system_to_a_lower_id_wherever_the_ship_stands() {
    let mut session = after(&with_systems(building(1), 1), [move_to(14, 602)]);
    let order = order_at(&session, 602, 14).replace("origin=602\n", "origin=601\n");
    consistent_step(&mut session, "renumbered", remove(601));
    let fleet = entity_text(&session, EntityKind::Fleet, 1);
    assert!(fleet.contains(&order), "the order is at 601: {fleet}");
}

/// `text` with the block `key` of a fleet, two tabs in, cut out.
fn without(text: &str, key: &str) -> String {
    let start = text.find(&format!("\t\t{key}=\n")).expect("the block");
    let end = start + text[start..].find("\n\t\t}\n").expect("its end") + "\n\t\t}\n".len();
    [&text[..start], &text[end..]].concat()
}

/// The order to build at `planet` of `system`, at the point it stands at in `sample`.
fn order_at(sample: &Session, system: u32, planet: u32) -> String {
    let bodies = planets(sample, system);
    let at = bodies.iter().find(|body| body.id == planet);
    build_order(
        planet,
        at.and_then(|body| body.at).expect("a point"),
        system,
    )
}

/// The 4.5 sample with fleet `fleet` under order to build at planet 14, and two systems added.
fn building(fleet: u32) -> Session {
    let order = order_at(&open_4_5(), ALARI, 14);
    with_systems(open_4_5_edited(|text| order_build(text, fleet, &order)), 2)
}

/// A ship whose order is to build in a system that goes stands idle where it is, as `MoveFleet`
/// leaves one, in the orbit it was in. The planet it was to build at went first.
#[test]
fn a_build_order_goes_with_the_system_it_names() {
    let goes = |fleet: u32| {
        let mut session = after(&building(fleet), [move_to(14, 601), delete(14)]);
        let left = session.clone();
        let held = entity_text(&session, EntityKind::Fleet, fleet);
        assert!(held.contains("\t\t\t\t\torigin=601\n"), "{held}");
        consistent_step(&mut session, "the system", remove(601));
        let stands = entity_text(&session, EntityKind::Fleet, fleet);
        (left, held, stands)
    };
    // Fleet 1 stands idle in orbit of planet 1122, with more orders queued.
    let (_, held, stands) = goes(1);
    assert!(held.contains("\t\t\t\t\tplanet=1122\n"), "{held}");
    let idle = without(&without(&held, "current_order"), "order");
    assert_eq!(stands, idle);

    // Fleet 12 is winding up for the jump out of system 270.
    let (left, held, stands) = goes(12);
    assert!(held.contains("state=move_wind_up\n"), "{held}");
    let parked = Op::MoveFleet {
        fleet: 12,
        system: 270,
        at: (-102.68884, -138.56771),
        body: None,
    };
    let parked = after(&left, [parked]);
    assert_eq!(stands, entity_text(&parked, EntityKind::Fleet, 12));
}

/// Fleet 9 stands in orbit of planet 2850 in the second of the added systems, which takes the id
/// of the one its order names.
#[test]
fn a_ship_loses_its_build_order_in_a_system_that_takes_the_id() {
    let there = [move_to(14, 601), delete(14), move_to(2850, 602)];
    let mut session = after(&building(9), there);
    let held = entity_text(&session, EntityKind::Fleet, 9);
    consistent_step(&mut session, "the system", remove(601));
    let idle = without(&without(&held, "current_order"), "order");
    assert!(idle.contains("\t\t\t\torigin=602\n"), "{idle}");
    assert_eq!(
        entity_text(&session, EntityKind::Fleet, 9),
        idle.replace("origin=602\n", "origin=601\n")
    );
}

/// Fleet 779 of the 4.4 sample is between systems. It loses the order alone and comes out where
/// it was going.
#[test]
fn a_ship_in_hyperspace_loses_its_build_order_alone() {
    let sample = open();
    let planet = planet_ids(&sample, 451)[1];
    let order = order_at(&sample, 451, planet);
    let added = with_systems(open_edited(|text| order_build(text, 779, &order)), 1);
    let first = added.graph().order.iter().copied().max().expect("a system");
    let mut session = after(&added, [move_to(planet, first), delete(planet)]);
    let held = entity_text(&session, EntityKind::Fleet, 779);
    assert!(held.contains(&format!("origin={first}\n")), "{held}");
    consistent_step(&mut session, "the system", remove(first));
    let stands = entity_text(&session, EntityKind::Fleet, 779);
    assert_eq!(stands, without(&held, "current_order"));
}

/// A reroll keeps the system's id, so an order to build there still names it.
#[test]
fn a_build_order_stays_when_its_system_is_rolled_again() {
    let mut session = after(&building(1), [move_to(14, 601), delete(14)]);
    let held = entity_text(&session, EntityKind::Fleet, 1);
    consistent_step(&mut session, "the reroll", reroll(601));
    assert_eq!(entity_text(&session, EntityKind::Fleet, 1), held);
}

/// Two habitats stand in one system, one of them moved in. The system's `has_habitat`, which the
/// other wrote, goes with the last of them, and so does that of the system the first came from.
#[test]
fn a_flag_kept_for_a_habitat_that_moved_in_goes_with_that_one() {
    let opened = with_systems(open_4_5(), 2);
    let round = |host: u32| {
        let Op::AddHabitat { habitat, .. } = habitat(false) else {
            unreachable!("a habitat");
        };
        Op::AddHabitat {
            body: host,
            habitat,
        }
    };
    let (held, there) = adds(&opened, 602, &[round(planet_ids(&opened, 602)[1])]);
    let (held, here) = adds(&held, ALARI, &[round(4)]);
    let mut session = after(&held, [move_to(here[0], 602)]);
    consistent_step(&mut session, "the first", delete(there[0]));
    assert!(system_text(&session, 602).contains("\t\t\thas_habitat="));
    consistent_step(&mut session, "the last", delete(here[0]));
    for system in [602, ALARI] {
        assert_eq!(system_text(&session, system), system_text(&opened, system));
    }
}

/// A habitat round planet 4 of the 4.5 sample, which has none, with an orbital or without.
fn habitat(orbital: bool) -> Op {
    let Op::AddHabitat { mut habitat, body } = sol_habitat() else {
        unreachable!("a habitat");
    };
    habitat.orbital = orbital.then(|| HabitatOrbital {
        kind: "habitat_major_orbital".to_owned(),
        owner: Some(0),
        culture: None,
        name: None,
        system_name: None,
    });
    Op::AddHabitat { body, habitat }
}

/// Moved before it goes, a habitat leaves neither its host's flag nor its system's, and the last
/// one takes the orbital.
#[test]
fn a_moved_habitat_goes_from_the_body_it_was_built_round() {
    let opened = with_systems(open_4_5(), 2);
    for orbital in [false, true] {
        let (added, habitats) = adds(&opened, ALARI, &[habitat(orbital)]);
        let id = habitats[0];
        let centre = Op::SetBodyParent {
            system: ALARI,
            body: id,
            parent: Parent::Centre,
            radius: 70.0,
            angle: 0.0,
        };
        let ways = [
            ("elsewhere", vec![move_to(id, 216)], delete(id)),
            ("round the star", vec![centre], delete(id)),
            ("with its system", vec![move_to(id, 601)], remove(601)),
            ("in a reroll", vec![move_to(id, 602)], reroll(602)),
        ];
        for (way, moves, goes) in ways {
            let what = format!("{way}, orbital {orbital}");
            let mut session = after(&added, moves);
            consistent_step(&mut session, &what, goes);
            assert_eq!(planet_text(&session, 4), planet_text(&opened, 4), "{what}");
            assert_eq!(
                system_text(&session, ALARI),
                system_text(&opened, ALARI),
                "{what}"
            );
            assert!(!text(&session).contains("habitat_major_orbital"), "{what}");
        }
    }
}

/// The habitat's host stands in a system that takes a lower id as the habitat goes with another.
#[test]
fn a_habitat_leaves_a_host_whose_system_takes_a_lower_id() {
    let opened = with_systems(open_4_5(), 2);
    let host = planet_ids(&opened, 602)[1];
    let Op::AddHabitat { habitat, .. } = habitat(true) else {
        unreachable!("a habitat");
    };
    let add = Op::AddHabitat {
        body: host,
        habitat,
    };
    let (added, habitats) = adds(&opened, 602, &[add]);
    let mut session = after(&added, [move_to(habitats[0], 601)]);
    consistent_step(&mut session, "both", remove(601));
    let expected = after(&opened, [remove(601)]);
    assert_eq!(planet_text(&session, host), planet_text(&expected, host));
    assert_eq!(system_text(&session, 601), system_text(&expected, 601));
    assert!(!text(&session).contains("habitat_major_orbital"));
}

/// A precursor's region flag, its name and the start its intro leaves.
type Start = (&'static str, &'static str, fn() -> PrecursorStart);
const BAOL: Start = ("precursor_baol_1", "Baol", baol_start);
const ZRONI: Start = ("precursor_zroni_1", "Zroni", zroni_start);
const SCOPED: Start = ("precursor_2", "Scoped", scoped_start);

fn start(body: u32, (key, name, start): Start) -> Op {
    add_on(0, key, name, start(), Some(body))
}

fn end((key, name, start): Start) -> Op {
    remove_on(0, key, name, start(), None)
}

#[test]
fn a_start_goes_from_the_system_it_flagged_when_its_planet_has_moved() {
    let opened = open_4_6();
    for of in [BAOL, ZRONI, SCOPED] {
        let mut session = after(&opened, [start(PLANET, of), move_to(PLANET, ELSEWHERE)]);
        consistent_step(&mut session, of.1, end(of));
        let expected = after(&opened, [move_to(PLANET, ELSEWHERE)]);
        assert_same(&session, &expected, of.1);
    }
}

/// The lines of the save that name the scoped start's planet or system, without indentation or
/// date.
fn scoped_flags(session: &Session) -> Vec<String> {
    let text = text(session);
    let named = (text.lines()).filter_map(|line| line.trim().split_once('='));
    let mut names: Vec<String> = named
        .filter(|(name, _)| name.starts_with("sgf_start_") && *name != "sgf_start_intro")
        .map(|(name, _)| name.to_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_flag_named_for_an_added_planet_goes_with_it() {
    let (added, bodies) = adds(&open_4_6(), SYSTEM, &[barren(SYSTEM, None, &[])]);
    let mut session = after(&added, [start(bodies[0], SCOPED)]);
    consistent_step(&mut session, "the planet", delete(bodies[0]));
    // The system stays, and so do the flags named for it on itself and on the country.
    let system = format!("sgf_start_system_{SYSTEM}");
    assert_eq!(scoped_flags(&session), [system.clone(), system]);
}

#[test]
fn a_flag_named_for_an_added_system_follows_it_and_goes_with_it() {
    let opened = with_systems(open_4_6(), 2);
    let planet = planet_ids(&opened, 601)[1];
    let mut session = after(&opened, [start(planet, SCOPED)]);
    consistent_step(&mut session, "the first", remove(600));
    let expected = after(&opened, [remove(600), start(planet, SCOPED)]);
    assert_same(&session, &expected, "at the lower id");

    let kept = session.clone();
    consistent_step(&mut session, "the start", end(SCOPED));
    assert_same(
        &session,
        &after(&opened, [remove(600)]),
        "without the start",
    );

    session = after(&kept, [move_to(planet, ELSEWHERE)]);
    consistent_step(&mut session, "the second", remove(600));
    let named = format!("sgf_start_planet_{planet}");
    assert_eq!(scoped_flags(&session), [named.clone(), named]);
    consistent_step(&mut session, "the start, moved", end(SCOPED));
    assert_eq!(scoped_flags(&session), [""; 0]);
}

/// A structure on the star of `system` whose construction gives `body` a deposit and a modifier.
fn constructed(system: u32, star: u32, body: u32) -> Op {
    let Op::AddMegastructure { mut spec, .. } = sol_nexus() else {
        unreachable!("a megastructure");
    };
    let sgf_core::ops::NewMegastructurePlace::Body { body: on, .. } = &mut spec.at else {
        unreachable!("on a body");
    };
    *on = star;
    spec.construction = Some(MegastructureConstruction {
        modifiers: vec![ConstructionModifier {
            on: ModifierHost::Body { body },
            timed: TimedModifier {
                modifier: "mineral_poor".to_owned(),
                days: None,
            },
        }],
        deposits: vec![ConstructionDeposit {
            body,
            kind: "d_minerals_3".to_owned(),
        }],
        variables: Vec::new(),
    });
    Op::AddMegastructure { system, spec }
}

/// A planet that takes the id of one a structure's construction marked keeps its own deposit and
/// modifier when the structure goes, and the structure takes back what it wrote once the first
/// planet is there again.
#[test]
fn a_structure_takes_nothing_off_a_planet_added_after_it() {
    let opened = with_systems(open_4_5(), 1);
    let star = planet_ids(&opened, 601)[0];
    let add = barren(601, None, &["d_minerals_3"]);
    let (added, bodies) = adds(&opened, 601, &[barren(601, None, &[])]);
    let body = bodies[0];
    let structure = Op::RemoveMegastructure { megastructure: 16 };
    let built = after(&added, [constructed(601, star, body)]);
    let mark = Op::AddBodyModifier {
        body,
        modifier: "mineral_poor".to_owned(),
        days: vec![-1],
        feature: None,
        flags: Vec::new(),
    };
    let ops = [delete(body), add.clone(), mark.clone()];
    let mut session = after(&built, ops);
    consistent_step(&mut session, "the structure", structure.clone());
    let expected = after(&opened, [add, mark]);
    assert_same(&session, &expected, "the later planet");

    for _ in 0..4 {
        session.undo().expect("undo").expect("an edit");
    }
    assert_same(&session, &built, "undone");
    apply(&mut session, [structure]);
    assert_same(&session, &added, "the first planet");
}

/// A planet and its moon that hold all the anomalies a country has found.
#[test]
fn a_list_of_anomalies_goes_with_the_last_planet_on_it() {
    let moon = [barren(SYSTEM, Some(PLANET), &[])];
    let (added, moons) = adds(&open_4_6(), SYSTEM, &moon);
    let find = |body| {
        [
            Op::SetSurveyed {
                country: 0,
                body,
                surveyed: true,
            },
            Op::AddAnomaly {
                body,
                category: "asteroid_uninhabitable_category".to_owned(),
            },
        ]
    };
    let list = |session: &Session| {
        let country = entity_text(session, EntityKind::Country, 0);
        let at = country.find("\t\t\tanomalies=\n")?;
        let end = country[at..].find("}\n").expect("its end");
        Some(country[at..at + end].to_owned())
    };
    assert_eq!(list(&added), None, "the player has found none");
    let found = after(&added, [find(PLANET), find(moons[0])].concat());
    let held = format!(
        "\t\t\tanomalies=\n\t\t\t{{\n\t\t\t\t{PLANET} {} \n\t\t\t",
        moons[0]
    );
    assert_eq!(list(&found), Some(held));
    for goes in [delete(PLANET), Op::DeleteSystem { system: SYSTEM }] {
        let mut session = found.clone();
        consistent_step(&mut session, "both", goes);
        assert_eq!(list(&session), None);
    }
}
