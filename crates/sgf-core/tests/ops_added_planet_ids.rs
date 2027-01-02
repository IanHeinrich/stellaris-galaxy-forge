//! What names an added planet by its id goes when the planet does, because a planet added
//! later takes the id: with its system on its own or as one of several, in a reroll, and
//! alone.

use sgf_core::entity::get_planet_page;
use sgf_core::ops::{EventTargetOf, Op};
use sgf_core::session::Session;

use crate::common;
use common::diff::consistent_step;
use common::line_diff::line_diff;
use common::spec::{SAMPLE_4_5, SAMPLES, rerolled, small};
use common::{open_4_5, planet_ids, text};

const PLAYER: u32 = 0;
const SITE: &str = "site_lost_moments";
/// A fleet of the 4.5 sample that stands idle.
const FLEET: u32 = 170;

fn dig_site(body: u32) -> Op {
    Op::AddDigSite {
        body,
        site_type: SITE.to_owned(),
        difficulty: 1,
        days: None,
    }
}

/// An anomaly on `body` the player has found.
fn found_anomaly(body: u32) -> [Op; 2] {
    [
        Op::SetSurveyed {
            country: PLAYER,
            body,
            surveyed: true,
        },
        Op::AddAnomaly {
            body,
            category: "asteroid_uninhabitable_category".to_owned(),
        },
    ]
}

fn event_target(name: &str, target: EventTargetOf) -> Op {
    Op::AddEventTarget {
        name: name.to_owned(),
        target,
    }
}

fn apply(session: &mut Session, ops: impl IntoIterator<Item = Op>) {
    for op in ops {
        let sent = format!("{op:?}");
        (session.apply(op)).unwrap_or_else(|e| panic!("{sent}: {e}"));
    }
}

/// `sample` with its spike system added, and that system's planets.
fn with_spike(sample: &common::spec::Sample) -> (Session, Vec<u32>) {
    let mut session = (sample.open)();
    let spec = (sample.spike)();
    apply(&mut session, [Op::AddSystemFromSpec { spec }]);
    let planets = planet_ids(&session, sample.id).split_off(1);
    (session, planets)
}

#[track_caller]
fn assert_same(session: &Session, expected: &Session, what: &str) {
    let (held, wanted) = (text(session), text(expected));
    let diff = || line_diff(&wanted, &held, ("wanted", "held"));
    assert!(held == wanted, "{what}: {}", diff());
}

/// The type of the dig site on `body`.
fn site_on(session: &Session, body: u32) -> Option<String> {
    let page = get_planet_page(session.doc(), body).expect("the planet");
    page.dig_site.map(|site| site.kind)
}

/// Edits that each name one of `planets`, bodies of system 601 of the 4.5 sample, by its id.
fn naming(planets: &[u32]) -> Vec<(&'static str, Vec<Op>)> {
    let (body, system) = (planets[0], SAMPLE_4_5.id);
    vec![
        ("dig site", vec![dig_site(body)]),
        ("found anomaly", found_anomaly(body).to_vec()),
        (
            "event target",
            vec![event_target("sgf_planet", EventTargetOf::Body { body })],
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

/// `FLEET` parked in the spike's system on the 4.5 sample, in orbit of `body` or of nothing.
fn park(body: Option<u32>) -> Op {
    Op::MoveFleet {
        fleet: FLEET,
        system: SAMPLE_4_5.id,
        at: (40.0, 0.0),
        body,
    }
}

#[test]
fn a_removed_system_takes_its_dig_site_and_its_found_anomaly() {
    for sample in &SAMPLES {
        let (mut session, planets) = with_spike(sample);
        apply(&mut session, [dig_site(planets[0])]);
        apply(&mut session, found_anomaly(planets[1]));
        let remove = Op::RemoveSystem { system: sample.id };
        consistent_step(&mut session, sample.label, remove);
        assert_same(&session, &(sample.open)(), sample.label);

        let spec = (sample.spike)();
        apply(&mut session, [Op::AddSystemFromSpec { spec }]);
        assert_eq!(site_on(&session, planets[0]), None, "{}", sample.label);
        apply(&mut session, [dig_site(planets[0])]);
    }
}

#[test]
fn a_dig_site_stays_with_its_planet_when_its_system_takes_a_lower_id() {
    for sample in &SAMPLES {
        let (first, second) = (sample.id, sample.id + 1);
        let (mut session, planets) = with_spike(sample);
        let spec = small("Tau_Ceti", sample.spots[0], vec![sample.near[0]]);
        apply(&mut session, [Op::AddSystemFromSpec { spec }]);
        let kept = planet_ids(&session, second)[1];
        apply(&mut session, [dig_site(planets[0]), dig_site(kept)]);
        apply(&mut session, found_anomaly(planets[1]));
        apply(&mut session, found_anomaly(kept));

        let remove = Op::RemoveSystem { system: first };
        consistent_step(&mut session, sample.label, remove);
        assert!(planet_ids(&session, first).contains(&kept));
        let page = get_planet_page(session.doc(), kept).expect("the planet");
        assert_eq!(page.dig_site.expect("its site").kind, SITE);
        assert_eq!(page.anomaly.expect("its anomaly").found_by, [PLAYER]);

        let remove = Op::RemoveSystem { system: first };
        consistent_step(&mut session, sample.label, remove);
        assert_same(&session, &(sample.open)(), sample.label);

        for _ in 0..2 {
            session.undo().expect("undo").expect("a removal");
        }
        let remove = Op::RemoveSystems {
            systems: vec![first, second],
        };
        consistent_step(&mut session, sample.label, remove);
        assert_same(&session, &(sample.open)(), sample.label);
    }
}

#[test]
fn what_names_an_added_planet_goes_with_it_however_it_goes() {
    let system = SAMPLE_4_5.id;
    let (added, planets) = with_spike(SAMPLE_4_5);
    let ways = [
        ("removed", Op::RemoveSystem { system }),
        (
            "rerolled",
            Op::ReplaceSystemFromSpec {
                system,
                spec: rerolled((SAMPLE_4_5.spike)()),
            },
        ),
        ("deleted", Op::DeleteBody { body: planets[0] }),
    ];
    for (way, goes) in ways {
        let mut expected = added.clone();
        apply(&mut expected, [goes.clone()]);
        for (what, edits) in naming(&planets) {
            let mut session = added.clone();
            apply(&mut session, edits);
            consistent_step(&mut session, &format!("{what} {way}"), goes.clone());
            assert_same(&session, &expected, &format!("{what} {way}"));
        }
        if way != "removed" {
            let mut session = added.clone();
            apply(&mut session, [park(Some(planets[0])), goes.clone()]);
            apply(&mut expected, [park(None)]);
            assert_same(&session, &expected, &format!("a fleet in orbit {way}"));
        }
    }
}

#[test]
fn an_event_target_follows_its_system_to_a_lower_id_and_goes_with_it() {
    let (first, second) = (SAMPLE_4_5.id, SAMPLE_4_5.id + 1);
    let (mut session, _) = with_spike(SAMPLE_4_5);
    let spec = small("Tau_Ceti", SAMPLE_4_5.spots[0], vec![SAMPLE_4_5.near[0]]);
    let target = |name, system| event_target(name, EventTargetOf::System { system });
    apply(
        &mut session,
        [
            Op::AddSystemFromSpec { spec },
            target("sgf_first", first),
            target("sgf_second", second),
        ],
    );
    let remove = Op::RemoveSystem { system: first };
    consistent_step(&mut session, "the first", remove.clone());
    let held = text(&session);
    assert!(!held.contains("\"sgf_first\""));
    let named = format!("id={first}\n\topener_id=4294967295\n\tname=\"sgf_second\"\n");
    assert!(held.contains(&named), "the second's target names #{first}");

    consistent_step(&mut session, "the second", remove);
    assert_same(&session, &open_4_5(), "both removed");
}
