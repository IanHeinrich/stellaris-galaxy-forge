//! The stations a planet moved to another system takes along, and the fleet lists of the
//! systems they leave and join, with an Orbital Ring's starbase and the fleets parked there.

use sgf_core::entity::views::EntityKind;
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::views::{PlanetMoveWarning, PlanetMoveWarningKind};

use crate::common;
use crate::ops_bodies::{assert_near, drawn, move_body};
use crate::ops_bodies_orbitals::from_body;
use crate::ops_move_planet::{body, fleets, move_planet, with_planet};
use common::diff::{consistent_step, round_trip, snapshot_step};
use common::edit::{open_4_5_edited, replace_once, system_text};
use common::spec::{dorellion, mura};
use common::{current, entity_text, open_4_5, text};

/// Gas giant 10 of the 4.5 sample's home system 169 has moons 11, 12 and 13 and no owner.
/// Country 0 controls it through research station fleet 365, and moon 13 through mining
/// station 364. System 2 has no fleets, so no `fleet_presence`.
#[test]
fn a_planet_with_stations_takes_them_along() {
    let mut session = open_4_5();
    assert!(fleets(&session, 169).contains(&365));
    assert!(fleets(&session, 2).is_empty());
    let result = snapshot_step(&mut session, "stations", move_planet(10, 2));
    assert!(
        result.entry.description.to_string().starts_with(
            "Moved planet #10 and its 3 moons from Alari system #169 to Millistamu #2, at orbit 271, with 2 stations;"
        ),
        "{}",
        result.entry.description
    );
    assert_eq!(fleets(&session, 2), [365, 364]);
    let home = fleets(&session, 169);
    assert!(!home.contains(&365) && !home.contains(&364), "{home:?}");

    session.undo().expect("undo").expect("an op to undo");
    assert!(fleets(&session, 2).is_empty());
    assert!(fleets(&session, 169).contains(&365));
}

/// Planet 14 of system 169 has research station 363; system 216 lists fleet 329.
#[test]
fn a_station_joins_a_systems_fleets() {
    let mut session = open_4_5();
    let result = session.apply(move_planet(14, 216)).expect("move 14");
    assert!(
        result.entry.description.to_string().starts_with(
            "Moved planet #14 and its station from Alari system #169 to Kazam system #216"
        ),
        "{}",
        result.entry.description
    );
    assert_eq!(fleets(&session, 216), [329, 363]);
    round_trip(open_4_5(), move_planet(14, 216));
}

/// Planet 14's station 363 stands in system 169, and fleet 329 in system 216.
/// `shipclass_orbital_station` is pointed at a fleet the save lacks, then at 329: neither
/// goes to system 2, and 363, which still orbits the planet, does.
#[test]
fn a_station_that_is_gone_or_elsewhere_stays_out_of_the_move() {
    for station in ["4000000", "329"] {
        let mut session = with_planet(14, |entity| {
            entity.replace(
                "shipclass_orbital_station=363",
                &format!("shipclass_orbital_station={station}"),
            )
        });
        let mut home = fleets(&session, 169);
        home.retain(|&fleet| fleet != 363);
        session.apply(move_planet(14, 2)).expect("move 14");
        assert_eq!(
            [169, 216, 2].map(|id| fleets(&session, id)),
            [home, vec![329], vec![363]]
        );
    }
}

/// Mura and Dorellion are added to the 4.5 sample as systems 601 and 602, and gas giant 10
/// with its stations 364 and 365 moves into 602. Removing 601 makes 602 system 601, and
/// every coordinate that named 602 now names 601.
#[test]
fn a_renumbered_system_takes_its_stations_along() {
    let mut session = open_4_5();
    for spec in [mura(), dorellion()] {
        session.apply(Op::AddSystemFromSpec { spec }).expect("add");
    }
    session.apply(move_planet(10, 602)).expect("move 10");
    assert!(fleets(&session, 602).contains(&364));
    let before = current(&session);
    assert!(text(&session).contains("origin=602\n"));

    session
        .apply(Op::RemoveSystem { system: 601 })
        .expect("remove 601");
    let after = text(&session);
    assert!(
        !after.contains("origin=602\n"),
        "a coordinate still names 602"
    );
    let moved = fleets(&session, 601);
    assert!(moved.contains(&364) && moved.contains(&365), "{moved:?}");

    session.undo().expect("undo").expect("an op to undo");
    assert_eq!(current(&session), before);
}

/// The ids system `system`'s list `key` holds.
fn listed(session: &Session, system: u32, key: &str) -> Vec<u32> {
    let text = system_text(session, system);
    let Some((_, list)) = text.split_once(&format!("\t\t{key}=\n\t\t{{\n")) else {
        return Vec::new();
    };
    let (ids, _) = list.split_once('}').expect("the list's end");
    ids.split_whitespace()
        .map(|id| id.parse().expect("an id"))
        .collect()
}

/// Colony 316 of system 400 with starbase 10 made an Orbital Ring. As a ring does, the starbase
/// stands after the system's own in `starbases`, its fleet 38 orbits the planet, and the
/// planet's `orbital_defence` names the fleet. A ring's fleet stands on its planet's point.
fn ringed() -> Session {
    ringed_with(|_| {})
}

/// [`ringed`] with `edit` made too.
fn ringed_with(edit: impl FnOnce(&mut String)) -> Session {
    open_4_5_edited(|text| {
        edit(text);
        replace_once(
            text,
            "\t\t10=\n\t\t{\n\t\t\tlevel=\"starbase_level_deep_space_citadel_3\"\n\t\t\ttype=\"sdeepspacecitadel\"\n",
            "\t\t10=\n\t\t{\n\t\t\tlevel=\"starbase_level_orbital_ring_tier_1\"\n\t\t\ttype=\"sorbital_ring\"\n",
        );
        let own = "\t\t\t\tx=-22.8584\n\t\t\t\ty=-75.6757\n\t\t\t\torigin=400\n";
        replace_once(
            text,
            own,
            "\t\t\t\tx=-44.4584\n\t\t\t\ty=-54.0757\n\t\t\t\torigin=400\n\t\t\t\tvisual_height=-150\n",
        );
    })
}

/// System 216 is nobody's, so its `starbases` opens with the null id, before waystation 53.
#[test]
fn a_colony_takes_its_orbital_ring_along() {
    let mut session = ringed();
    assert_eq!(listed(&session, 400, "starbases"), [12, 10, 11]);
    let result = consistent_step(&mut session, "ring", move_planet(316, 216));
    assert!(
        result.entry.description.to_string().contains("1 starbase"),
        "{}",
        result.entry.description
    );

    assert_eq!(listed(&session, 400, "starbases"), [12, 11]);
    assert_eq!(listed(&session, 216, "starbases"), [4_294_967_295, 53, 10]);
    assert!(!fleets(&session, 400).contains(&38));
    assert_eq!(fleets(&session, 216), [329, 38]);
    // Station ship 54 has an aura and stops fleets.
    for key in ["aura_presence", "ftl_inhibitor_presence"] {
        assert_eq!(listed(&session, 400, key), [113, 126], "{key}");
        assert_eq!(listed(&session, 216, key), [54], "{key}");
    }

    let (x, y) = body(&session, 216, 316).at.expect("a point");
    let fleet = entity_text(&session, EntityKind::Fleet, 38);
    let place = format!("x={x}\n\t\t\t\ty={y}\n\t\t\t\torigin=216\n\t\t\t\tvisual_height=-150\n");
    assert!(fleet.contains(&place), "{place} is not in {fleet}");
    assert!(!fleet.contains("origin=400"), "{fleet}");
    for ship in 54..=66 {
        let ship = entity_text(&session, EntityKind::Ship, ship);
        assert!(!ship.contains("origin=400"), "{ship}");
        assert!(ship.contains("origin=216"), "{ship}");
    }

    session.apply(move_planet(316, 400)).expect("move it back");
    assert_eq!(listed(&session, 400, "starbases"), [12, 11, 10]);
    assert_eq!(listed(&session, 216, "starbases"), [4_294_967_295, 53]);
    assert!(fleets(&session, 400).contains(&38));
}

/// The first of a system's `starbases` owns it, so the starbase stays when the planet it
/// orbits goes.
#[test]
fn a_systems_own_starbase_stays() {
    let mut session = open_4_5_edited(|text| {
        replace_once(
            text,
            "\t\tstarbases=\n\t\t{\n\t\t\t12 10 11 \n",
            "\t\tstarbases=\n\t\t{\n\t\t\t10 12 11 \n",
        );
    });
    session.apply(move_planet(316, 216)).expect("move 316");
    assert_eq!(listed(&session, 400, "starbases"), [10, 12, 11]);
    assert!(fleets(&session, 400).contains(&38));
    assert_eq!(fleets(&session, 216), [329]);
}

/// Arkship fleet 8 is parked at planet 1896 of system 143: its ship 12 has an aura and carries
/// colony 2.
#[test]
fn a_parked_arkship_goes_with_its_planet() {
    let mut session = open_4_5();
    let result = consistent_step(&mut session, "arkship", move_planet(1896, 216));
    assert!(
        result.entry.description.to_string().contains("1 fleet"),
        "{}",
        result.entry.description
    );
    assert_eq!(fleets(&session, 216), [329, 8]);
    for (key, id) in [("aura_presence", 12), ("ship_colonies", 2)] {
        assert!(listed(&session, 143, key).is_empty(), "{key}");
        assert_eq!(listed(&session, 216, key), [id], "{key}");
    }
}

/// [`ringed`] with fleet 41 of system 400, docked at the system's own starbase 12, docked at
/// ring 10 instead. Fleet 42 stays at 12.
fn docked() -> Session {
    ringed_with(|text| {
        let fleet = text.find("\nfleet=\n").expect("the fleets");
        let fleet = fleet + text[fleet..].find("\n\t41=\n").expect("fleet 41");
        let docked = "\t\t\t\t\tstarbase=12\n";
        let at = fleet + text[fleet..].find(docked).expect("its starbase");
        text.replace_range(at..at + docked.len(), "\t\t\t\t\tstarbase=10\n");
    })
}

#[test]
fn a_fleet_docked_at_the_ring_goes_with_it() {
    let mut session = docked();
    let result = consistent_step(&mut session, "docked", move_planet(316, 216));
    assert!(
        result.entry.description.to_string().contains("1 fleet"),
        "{}",
        result.entry.description
    );
    let left = fleets(&session, 400);
    assert!(!left.contains(&41) && left.contains(&42), "{left:?}");
    let joined = fleets(&session, 216);
    assert!(joined.contains(&38) && joined.contains(&41), "{joined:?}");
    let fleet = entity_text(&session, EntityKind::Fleet, 41);
    assert!(fleet.contains("\t\t\t\t\tstarbase=10\n"), "{fleet}");
    assert!(!fleet.contains("origin=400"), "{fleet}");
}

/// Planet 316 moved within system 400 takes ring 10 and the fleet docked there, and leaves the
/// one docked at the system's own starbase.
#[test]
fn a_fleet_docked_at_the_ring_moves_with_its_planet() {
    let mut session = docked();
    let offsets = [38, 41].map(|fleet| from_body(&session, 400, fleet, 316));
    let stays = entity_text(&session, EntityKind::Fleet, 42);
    let radius = drawn(&session, 400, 316);
    consistent_step(&mut session, "within", move_body(400, 316, radius, 300.0));
    for (fleet, offset) in [38, 41].into_iter().zip(offsets) {
        let what = format!("{fleet} from 316");
        assert_near(from_body(&session, 400, fleet, 316), offset, &what);
    }
    assert_eq!(entity_text(&session, EntityKind::Fleet, 42), stays);
}

/// Country 16777226 owns ring 10's fleet, and country 0 system 169.
#[test]
fn a_ring_moved_into_another_countrys_system_warns() {
    let session = ringed();
    let warnings = |to| {
        let save = session.save("errors.doing.move_planets").expect("a save");
        save.planet_move_check(&[316], to, None).warnings
    };
    let warning = |kind| PlanetMoveWarning {
        planet: 316,
        kind,
        owner: 16_777_226,
        new_owner: 0,
    };
    assert_eq!(
        warnings(169),
        [
            warning(PlanetMoveWarningKind::Colony),
            warning(PlanetMoveWarningKind::Station),
        ]
    );
    assert!(warnings(216).is_empty(), "nobody owns system 216");
}

/// Fleet 1 of the 4.5 sample, given an order to start a megastructure at planet 14 of system
/// 169. The game builds at the order's `coordinate`, so it goes to system 216 with the planet.
#[test]
fn a_build_order_at_the_planet_goes_with_it() {
    let stood = body(&open_4_5(), 169, 14).at.expect("a point");
    let order = |(x, y): (f64, f64), system: u32| {
        format!(
            "\t\t\t\ttype=\"habitat_0\"\n\t\t\t\tcoordinate=\n\t\t\t\t{{\n\t\t\t\t\tx={x}\n\t\t\t\t\ty={y}\n\t\t\t\t\torigin={system}\n\t\t\t\t}}\n\t\t\t\tplanet=14\n"
        )
    };
    let mut session = open_4_5_edited(|text| {
        let fleets = text.find("\nfleet=\n").expect("the fleets");
        let start = "\t\tcurrent_order=\n";
        let at = fleets + text[fleets..].find(start).expect("fleet 1's order");
        let end = at + text[at..].find("\n\t\t}\n").expect("its end") + 1;
        let build = format!(
            "{start}\t\t{{\n\t\t\tbuild_megastructure_fleet_order=\n\t\t\t{{\n{}\t\t\t\tin_progress=yes\n\t\t\t}}\n",
            order(stood, 169)
        );
        text.replace_range(at..end, &build);
    });
    consistent_step(&mut session, "order", move_planet(14, 216));
    let stands = body(&session, 216, 14).at.expect("a point");
    let fleet = entity_text(&session, EntityKind::Fleet, 1);
    assert!(fleet.contains(&order(stands, 216)), "{fleet}");
}
