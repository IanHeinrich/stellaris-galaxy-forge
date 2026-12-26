//! A megastructure whose completion spawns a planet round the body it stands at, added to
//! the 4.5 sample: the row and the planet in one op, what is refused, what undo gives
//! back, and the planet removed on its own.

use sgf_core::entity::views::EntityKind;
use sgf_core::ops::{MegastructurePlace, NewMegastructure, NewPlanet, Op, TimedModifier};

use crate::common;
use common::diff::snapshot_step;
use common::edit::{ALARI, planet_text, system_text};
use common::examples::{ADDED_MEGASTRUCTURE, sol_shipyard};
use common::line_diff::line_diff;
use common::{assert_refusals, current, entity_text, open_4_5, text};

/// The id the 4.5 sample's first added planet takes.
const ADDED_PLANET: u32 = 16777273;

/// [`sol_shipyard`]'s spec.
fn shipyard() -> NewMegastructure {
    let Op::AddMegastructure { spec, .. } = sol_shipyard() else {
        unreachable!("sol_shipyard adds a megastructure");
    };
    spec
}

/// [`sol_shipyard`] with its planet changed by `change`.
fn with_planet(change: impl FnOnce(&mut NewPlanet)) -> Op {
    let mut spec = shipyard();
    change(spec.planet.as_mut().expect("a planet"));
    Op::AddMegastructure {
        system: ALARI,
        spec,
    }
}

#[test]
fn what_an_add_with_a_planet_refuses() {
    let mut session = open_4_5();
    let free = Op::AddMegastructure {
        system: ALARI,
        spec: NewMegastructure {
            at: MegastructurePlace::Free { x: 10.0, y: 10.0 }.into(),
            ..shipyard()
        },
    };
    let round_a_moon = Op::AddMegastructure {
        system: ALARI,
        spec: NewMegastructure {
            at: MegastructurePlace::Body { body: 3 }.into(),
            ..shipyard()
        },
    };
    let timed = |days: &[Option<u32>]| {
        with_planet(|planet| {
            planet.modifiers = days
                .iter()
                .map(|&days| TimedModifier {
                    modifier: "ringyard_alloys".to_owned(),
                    days,
                })
                .collect();
        })
    };
    assert_refusals(
        &mut session,
        [
            (
                free,
                "Can't add eq_shipyard_2 there, because it spawns a planet round the body it stands at, and it stands at none.",
            ),
            (
                round_a_moon,
                "Can't add eq_shipyard_2 there, because planet #3 orbits Alari planet #2, and Galaxy Forge can't put a planet round anything that orbits a planet.",
            ),
            (
                with_planet(|planet| planet.size = 0),
                "A planet's size can't be zero.",
            ),
            (
                with_planet(|planet| planet.at.radius = 0.0),
                "Use a number above 0 for a body's orbit.",
            ),
            (
                with_planet(|planet| planet.at.angle = f64::INFINITY),
                "Use a finite number.",
            ),
            (
                with_planet(|planet| planet.class = "two words".to_owned()),
                "Can't use \"two words\" as a planet class. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
            ),
            (
                with_planet(|planet| planet.name = "a \"quoted\" name".to_owned()),
                r#"Can't use "a \"quoted\" name" as a name key. Take out any quotation marks, backslashes and line breaks."#,
            ),
            (
                with_planet(|planet| planet.model = Some("two words".to_owned())),
                "Can't use \"two words\" as a model. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
            ),
            (
                with_planet(|planet| planet.flags = vec!["two words".to_owned()]),
                "Can't use \"two words\" as a planet flag. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
            ),
            (
                timed(&[Some(0)]),
                "A modifier can't last 0 days, or longer than a save can hold. Use -1 for one that never ends.",
            ),
            (
                timed(&[None, Some(30)]),
                "Can't use \"ringyard_alloys\" twice as a modifier.",
            ),
        ],
    );
}

/// The row stands on planet 2 as one without a planet does, and the ring planet orbits
/// planet 2 a hundred-thousandth out at save angle 180, listed by Alari after its last
/// `planet=` line and by planet 2 after its moon 3, with its flags dated the save's date and
/// its modifier for ever. Undo puts the bytes back.
#[test]
fn a_shipyard_spawns_its_ring_round_its_planet() {
    let mut session = open_4_5();
    let result = snapshot_step(&mut session, "megastructure_with_a_planet", sol_shipyard());
    assert_eq!(result.created.planets, [ADDED_PLANET]);
    assert_eq!(result.created.megastructures, [ADDED_MEGASTRUCTURE]);
    let host = planet_text(&session, 2);
    assert!(
        host.contains(&format!("megastructure={ADDED_MEGASTRUCTURE}")),
        "{host}"
    );
    assert!(host.contains(&format!(" {ADDED_PLANET}")), "{host}");
    assert!(
        system_text(&session, ALARI).contains(&format!("planet={ADDED_PLANET}")),
        "the system lists the planet"
    );
    let planet = entity_text(&session, EntityKind::Planet, ADDED_PLANET);
    for line in [
        "moon_of=2",
        "planet_class=\"pc_equatorial_shipyard\"",
        "modifier=\"ringyard_alloys\"",
        "days=-1",
    ] {
        assert!(planet.contains(line), "{line}: {planet}");
    }
    session.undo().expect("undo").expect("the add to undo");
    assert_eq!(current(&session), session.doc().original());
}

/// The planet goes and then the row, which leaves the save as it was opened, and the shipyard
/// added after that is written as the first was.
#[test]
fn a_shipyard_is_taken_out_planet_first_and_added_again() {
    let mut session = open_4_5();
    session.apply(sol_shipyard()).expect("the shipyard");
    let after_add = text(&session);
    session
        .apply(Op::DeleteBody { body: ADDED_PLANET })
        .expect("the ring planet");
    session
        .apply(Op::RemoveMegastructure {
            megastructure: ADDED_MEGASTRUCTURE,
        })
        .expect("the row");
    assert_eq!(current(&session), session.doc().original());
    session.apply(sol_shipyard()).expect("the shipyard again");
    assert!(
        text(&session) == after_add,
        "{}",
        line_diff(&after_add, &text(&session), ("added", "now"))
    );
}

/// The ring planet can be removed on its own: the row stays on planet 2, and undo puts the
/// planet back.
#[test]
fn the_planet_is_removed_on_its_own() {
    let mut session = open_4_5();
    session.apply(sol_shipyard()).expect("the shipyard");
    let after_add = current(&session);
    session
        .apply(Op::DeleteBody { body: ADDED_PLANET })
        .expect("the ring planet");
    let host = planet_text(&session, 2);
    assert!(
        host.contains(&format!("megastructure={ADDED_MEGASTRUCTURE}")),
        "{host}"
    );
    assert!(!host.contains(&ADDED_PLANET.to_string()), "{host}");
    assert!(!system_text(&session, ALARI).contains(&format!("planet={ADDED_PLANET}")));
    session.undo().expect("undo").expect("the removal to undo");
    assert_eq!(current(&session), after_add);
}
