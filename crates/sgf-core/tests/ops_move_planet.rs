//! Moving a save planet and its moons into another system, on the 4.x samples: each move's
//! diff, where the bodies read back, the colony lists, byte-exact undo, and what is refused.

use sgf_core::format::save::details::RawPlanet;
use sgf_core::ops::{Op, OpError, Subject};
use sgf_core::session::Session;
use sgf_core::views::OrbitPlacement;

use crate::common;
use common::diff::{round_trip, snapshot_step};
use common::edit::planet_text;
use common::spec::mura;
use common::{findings, open, open_4_5, open_edited_sample, planet_ids, planets};

pub(crate) fn move_planet(planet: u32, to: u32) -> Op {
    Op::MoveBodyToSystem {
        body: planet,
        to,
        at: None,
    }
}

/// Planet `id`'s entity in the 4.5 sample's `planets` section, as `edit` rewrites it.
pub(crate) fn with_planet(id: u32, edit: impl Fn(&str) -> String) -> Session {
    open_edited_sample(common::SAMPLE_4_5, |gamestate, _| {
        let planets = gamestate.find("\nplanets=\n").expect("the planets");
        let start = planets
            + gamestate[planets..]
                .find(&format!("\n\t\t{id}=\n"))
                .expect("the planet");
        let end = start + 1 + gamestate[start + 1..].find("\n\t\t}\n").expect("its end");
        let rewritten = edit(&gamestate[start..end]);
        gamestate.replace_range(start..end, &rewritten);
    })
}

/// Gas giant 99 of the 4.5 sample's system 140 has moons 100 and 101 and no owner. System
/// 216, which nobody owns, reaches 200.33 with its outermost planet 41, and its inner
/// radius is 230.
#[test]
fn a_neutral_planet_with_moons_moves_to_an_unowned_system() {
    let mut session = open_4_5();
    session.warm_details().expect("build details");
    let before = findings(&session);
    let counts = [140, 216].map(|id| session.graph().systems[&id].planet_count);

    let result = snapshot_step(&mut session, "neutral_with_moons", move_planet(99, 216));
    assert_eq!(
        result.entry.description.to_string(),
        "Moved planet #99 and its 2 moons from Tharbarite system #140 to Kazam system #216, at orbit 246; \
         set the inner radius of Kazam system #216 from 230 to 291.02"
    );
    assert_eq!(result.details_stale, [140, 216]);

    assert!(!planet_ids(&session, 140).contains(&99));
    assert!(planet_ids(&session, 216).ends_with(&[99, 100, 101]));
    assert_eq!(session.graph().systems[&140].planet_count, counts[0] - 3);
    assert_eq!(session.graph().systems[&216].planet_count, counts[1] + 3);
    let after = findings(&session);
    let new: Vec<_> = after.difference(&before).collect();
    assert!(new.is_empty(), "new findings: {new:?}");
}

/// Planet 402 is the only colony (13) of system 449; system 378 has no `colonies`. Both
/// are owned by country 16777226, which owns and controls 402.
#[test]
fn a_colony_moves_to_a_system_without_colonies() {
    let mut session = open_4_5();
    let result = snapshot_step(
        &mut session,
        "colony_to_a_system_without_colonies",
        move_planet(402, 378),
    );
    assert!(
        result
            .entry
            .description
            .to_string()
            .starts_with("Moved planet Linkirk I #402 from Linkirk #449 to Niamba #378, at orbit "),
        "{}",
        result.entry.description
    );
    assert!(planet_ids(&session, 378).contains(&402));
}

/// Planet 318 is colony 11 of system 400, whose `colonies` also lists 10; system 449
/// lists 13.
#[test]
fn a_colony_moves_between_two_colonised_systems() {
    let mut session = open_4_5();
    snapshot_step(
        &mut session,
        "colony_between_colonised_systems",
        move_planet(318, 449),
    );
    assert!(planet_ids(&session, 449).contains(&318));
    assert!(!planet_ids(&session, 400).contains(&318));
}

#[test]
fn moves_are_refused() {
    let mut session = open_4_5();
    let refusals = [
        (move_planet(99_999, 216), "Planet #99999 doesn't exist."),
        (move_planet(99, 99_999), "System #99999 doesn't exist."),
        (
            move_planet(99, 140),
            "Can't move planet #99 to Tharbarite system #140, because it's already there.",
        ),
        (
            move_planet(86, 216),
            "Can't move Trenacca #86 to another system, because it's a star. Only a planet can be moved.",
        ),
        (
            move_planet(807, 216),
            "Can't move Scorom #807 to another system, because it's a star. Only a planet can be moved.",
        ),
        (
            move_planet(619, 216),
            "Can't move Tuzhik #619 to another system, because it's a star. Only a planet can be moved.",
        ),
        (
            move_planet(1140, 216),
            "Can't move Subspace Rupture 1 #1140 to another system, because it's a star. Only a planet can be moved.",
        ),
    ];
    common::assert_refusals(&mut session, refusals);
}

/// Colony 402 of country 16777226 goes to system 216, which nobody owns. Country 11 owns
/// system 174, and colony 402 moved there under country 11 comes from system 449, which
/// country 11 does not own.
#[test]
fn a_colony_moves_to_any_system() {
    round_trip(open_4_5(), move_planet(402, 216));
    let session = with_planet(402, |entity| {
        entity
            .replace("owner=16777226", "owner=11")
            .replace("controller=16777226", "controller=11")
    });
    round_trip(session, move_planet(402, 174));
}

/// Colony 402 of country 16777226 as country 11 occupies it. Both keys stay as they are in a
/// system of its owner, its occupier, another country or nobody.
#[test]
fn an_occupied_planet_moves_and_stays_occupied() {
    let occupied = || {
        with_planet(402, |entity| {
            entity.replace("controller=16777226", "controller=11")
        })
    };
    for to in [378, 174, 169, 216] {
        round_trip(occupied(), move_planet(402, to));
        let mut session = occupied();
        session.apply(move_planet(402, to)).expect("the move");
        let planet = planet_text(&session, 402);
        for key in ["\t\t\towner=16777226\n", "\t\t\tcontroller=11\n"] {
            assert_eq!(planet.matches(key).count(), 1, "{to}: {planet}");
        }
        assert!(planet_ids(&session, to).contains(&402));
    }
}

/// Gas giant 59 of the 4.4 sample's system 189 has no owner, but its moon 61 is colony 3
/// of country 3, which owns systems 189 and 718. System 189 lists only colony 3; 718
/// lists 37.
#[test]
fn a_planet_with_a_colonised_moon_moves_between_its_owners_systems() {
    let mut session = open();
    let result = snapshot_step(&mut session, "colonised_moon", move_planet(59, 718));
    assert!(
        result.entry.description.to_string().starts_with(
            "Moved planet #59 and its 2 moons from Valmennax system #189 to Roschon #718"
        ),
        "{}",
        result.entry.description
    );
    assert!(planet_ids(&session, 718).contains(&61));
}

/// Country 3, which owns moon 61, does not own system 0.
#[test]
fn a_colonised_moon_moves_outside_its_owners_systems() {
    round_trip(open(), move_planet(59, 0));
}

/// Moon 61 holds the capital of country 3, in system 189.
#[test]
fn an_empires_capital_system_follows_the_planet_it_is_on() {
    let mut session = open();
    let capital = |session: &Session| {
        let countries = &session.graph().countries;
        let country = countries.iter().find(|country| country.id == 3);
        country.expect("country 3").capital_system
    };
    assert_eq!(capital(&session), Some(189));

    let moved = session.apply(move_planet(59, 0)).expect("move planet 59");
    assert_eq!(capital(&session), Some(0), "the move");
    assert!(moved.subjects.contains(&Subject::Country(3)), "{moved:?}");

    session.undo().expect("undo").expect("a move to undo");
    assert_eq!(capital(&session), Some(189), "the undo");
    session.redo().expect("redo").expect("a move to redo");
    assert_eq!(capital(&session), Some(0), "the redo");
}

/// System 216 of the 4.5 sample with its `planet=` lines taken out.
#[test]
fn a_system_without_bodies_is_refused() {
    let mut session = open_edited_sample(common::SAMPLE_4_5, |gamestate, _| {
        let systems = gamestate.find("\ngalactic_object=\n").expect("the systems");
        let start = systems + gamestate[systems..].find("\n\t216=\n").expect("system 216");
        let end = start + 1 + gamestate[start + 1..].find("\n\t}\n").expect("its end");
        let kept: Vec<&str> = gamestate[start..end]
            .split('\n')
            .filter(|line| !line.starts_with("\t\tplanet="))
            .collect();
        let kept = kept.join("\n");
        gamestate.replace_range(start..end, &kept);
    });
    let error = session.apply(move_planet(99, 216)).expect_err("no bodies");
    assert_eq!(
        error.to_string(),
        "Can't put a planet in Kazam system #216, because the save lists nothing there."
    );
}

/// Mura, added to the 4.5 sample as system 601, takes planet 99 from the save.
#[test]
fn an_added_system_holding_a_planet_from_the_save_is_not_removed() {
    let mut session = open_4_5();
    session
        .apply(Op::AddSystemFromSpec { spec: mura() })
        .expect("add Mura");
    session.apply(move_planet(99, 601)).expect("move 99 in");
    for op in [
        Op::RemoveSystem { system: 601 },
        Op::RemoveSystems { systems: vec![601] },
    ] {
        let error = session.apply(op).expect_err("it holds 99");
        assert_eq!(
            error.to_string(),
            "Move planet #99 out of Mura #601 first. It was in the save when you opened it, and an added system can only be removed or rerolled once nothing from the save is in it."
        );
    }
    assert_eq!(session.history().undo.len(), 2);
}

/// The fleets the details list as present in system `id`.
pub(crate) fn fleets(session: &Session, id: u32) -> Vec<u32> {
    let details = session.details().expect("details");
    let raw = details.raw(id).unwrap_or_else(|| panic!("system {id}"));
    raw.fleets.iter().map(|f| f.id).collect()
}

/// The point the details give body `id` of system `system`.
fn point_of(session: &Session, system: u32, id: u32) -> (f64, f64) {
    body(session, system, id).at.expect("a point")
}

pub(crate) fn body(session: &Session, system: u32, id: u32) -> RawPlanet {
    planets(session, system)
        .into_iter()
        .find(|p| p.id == id)
        .unwrap_or_else(|| panic!("body {id} in system {system}"))
}

#[track_caller]
fn assert_near(a: (f64, f64), b: (f64, f64)) {
    assert!(
        (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3,
        "{a:?} is not {b:?}"
    );
}

/// Moon 100 of gas giant 99 in system 140, moved to system 216 without 99.
#[test]
fn a_moon_moved_alone_becomes_a_planet() {
    let mut session = open_4_5();
    let result = snapshot_step(&mut session, "moon_alone", move_planet(100, 216));
    assert!(
        result
            .entry
            .description
            .to_string().starts_with("Moved moon #100 from Tharbarite system #140 to Kazam system #216 as a planet, at orbit "),
        "{}",
        result.entry.description
    );
    let moved = body(&session, 216, 100);
    assert!(!moved.moon && moved.parent.is_none(), "{moved:?}");
    assert!(planet_ids(&session, 140).contains(&101));
}

/// Planet 808 orbits companion star 807, and moon 58's planet 57 is gone from the save.
#[test]
fn a_planet_of_a_companion_star_and_a_moon_without_its_planet_move() {
    for (planet, named) in [(808, "planet Scorom I"), (58, "moon Mantle")] {
        round_trip(open_4_5(), move_planet(planet, 216));
        let mut session = open_4_5();
        let result = session
            .apply(move_planet(planet, 216))
            .unwrap_or_else(|e| panic!("move {planet}: {e}"));
        let described = format!("Moved {named} #{planet} from ");
        assert!(
            result.entry.description.to_string().starts_with(&described),
            "{}",
            result.entry.description
        );
        let moved = body(&session, 216, planet);
        assert!(!moved.moon && moved.parent.is_none(), "{moved:?}");
    }
}

/// Gas giant 99 of system 140 put at orbit 120, 315 degrees, in system 216; its moons 100
/// and 101 keep their places about it.
#[test]
fn a_planet_goes_where_it_is_placed() {
    let place = |radius, angle| Op::MoveBodyToSystem {
        body: 99,
        to: 216,
        at: Some(OrbitPlacement { radius, angle }),
    };
    let mut session = open_4_5();
    let old = point_of(&session, 140, 99);
    let stood = common::orbit_of(&session, 140, 99, None);
    let offsets = |session: &Session, system, from: (f64, f64)| {
        [100, 101].map(|moon| {
            let at = point_of(session, system, moon);
            (at.0 - from.0, at.1 - from.1)
        })
    };
    let moons = offsets(&session, 140, old);

    let result = session.apply(place(120.0, -45.0)).expect("place 99");
    assert_eq!(
        result.entry.description.to_string(),
        "Moved planet #99 and its 2 moons from Tharbarite system #140 to Kazam system #216, at orbit 120"
    );
    let angle = 315f64.to_radians();
    let new = point_of(&session, 216, 99);
    assert_near(new, (120.0 * angle.cos(), 120.0 * angle.sin()));
    assert_eq!(body(&session, 216, 99).orbit, Some(120.0));
    for (moved, was) in offsets(&session, 216, new).into_iter().zip(moons) {
        assert_near(moved, was);
    }

    session
        .apply(Op::MoveBodyToSystem {
            body: 99,
            to: 140,
            at: Some(stood),
        })
        .expect("move it back");
    assert_near(point_of(&session, 140, 99), old);
    round_trip(open_4_5(), place(120.0, -45.0));

    let mut session = open_4_5();
    let error = session.apply(place(0.0, 90.0)).expect_err("radius 0");
    assert_eq!(error.message(), "Use a number above 0 for a body's orbit.");
    let error = session.apply(place(120.0, f64::NAN)).expect_err("no angle");
    assert!(matches!(error, OpError::NotFinite), "{error:?}");
}
