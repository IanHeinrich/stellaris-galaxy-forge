//! What `keep_system` keeps of what is found in a system: its anomalies, dig sites, orbit lines,
//! inner radius and flags, and what of it stays behind with a body that does.

use sgf_core::ops::{
    BodyMarks, MegastructureDismantle, Op, PrimaryName, SpecAnomaly, SpecBody, SpecOrbitLine,
    SpecStar,
};
use sgf_core::saved_system::{KeptDigSite, KeptSystem, LayoutFlags, LeftKind};
use sgf_core::session::Session;

use crate::common;
use crate::keep_system::typed_system;
use common::kept::{add, keep, left};
use common::{SAMPLE_4_5_LATE, free_spots, holds, open_4_5};

/// What is found on a system's bodies comes back with it, on the same bodies; of its flags, only
/// those its layout sets.
#[test]
fn what_is_found_in_a_system_is_kept_with_it() {
    let moon = SpecBody::Moon { of: 0, index: 0 };
    let far = SpecBody::Satellite {
        star: SpecStar::Companion(1),
        index: 1,
    };
    let anomaly = |body, category: &str| SpecAnomaly {
        body,
        category: category.to_owned(),
    };
    let site = |body, site_type: &str| KeptDigSite {
        body,
        site_type: site_type.to_owned(),
    };
    let line = |orbit, around| SpecOrbitLine { orbit, around };
    let mut system = KeptSystem {
        flags: vec!["layout_star".to_owned(), "event_star".to_owned()],
        anomalies: vec![
            anomaly(SpecBody::Star, "star_cat"),
            anomaly(moon, "moon_cat"),
        ],
        dig_sites: vec![site(moon, "site_a"), site(far, "site_b")],
        orbit_lines: vec![line(200.0, None), line(25.0, Some(far))],
        inner_radius: Some(400.0),
        ..typed_system(PrimaryName::System)
    };
    system.planets[0].moons[0].flags = vec!["event_moon".to_owned(), "layout_moon".to_owned()];

    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    // A line written twice is drawn once.
    let mut twice = system.clone();
    twice.orbit_lines.push(line(25.0, Some(far)));
    let id = add(&mut session, twice, at);

    let flags = LayoutFlags {
        star: vec!["layout_star".to_owned(), "unset_star".to_owned()],
        planet: vec!["layout_moon".to_owned()],
        ..LayoutFlags::default()
    };
    let again = session
        .save("errors.doing.keep_system")
        .expect("a save")
        .keep_system(
            id,
            &MegastructureDismantle::default(),
            &flags,
            &BodyMarks::default(),
        )
        .expect("kept");
    system.flags = vec!["layout_star".to_owned()];
    system.planets[0].moons[0].flags = vec!["layout_moon".to_owned()];
    assert_eq!(again.left, []);
    assert_eq!(again.system.flags, system.flags);
    assert_eq!(again.system.planets[0].moons, system.planets[0].moons);
    assert_eq!(again.system.anomalies, system.anomalies);
    assert_eq!(again.system.dig_sites, system.dig_sites);
    assert_eq!(again.system.orbit_lines, system.orbit_lines);
    assert_eq!(again.system.inner_radius, system.inner_radius);
    assert_eq!(keep(&session, id).system.flags, Vec::<String>::new());

    session.undo().expect("undo");
    assert!(holds(&session, session.doc().original()), "undone at once");
}

/// A radius the bodies reach past gives way to the one the add works out.
#[test]
fn a_radius_too_small_for_the_bodies_is_not_written() {
    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    let system = KeptSystem {
        inner_radius: Some(10.0),
        ..typed_system(PrimaryName::System)
    };
    let id = add(&mut session, system, at);
    let radius = keep(&session, id).system.inner_radius.expect("a radius");
    assert!(radius > 200.0, "{radius}");
}

/// Pillath of the late 4.5 sample, whose moons of moons no copy has.
#[test]
fn a_find_on_a_body_left_behind_is_counted() {
    let mut session = Session::open(SAMPLE_4_5_LATE).expect("open 4.5-late");
    let before = keep(&session, 313);
    let details = session.details().expect("details");
    let raw = details.raw(313).expect("Pillath");
    let bodies: Vec<u32> = raw.planets.iter().map(|body| body.id).collect();
    let bare = |id: &&u32| {
        let held = raw
            .planets
            .iter()
            .any(|b| b.id == **id && b.anomaly.is_some());
        !held && !raw.sites.iter().any(|site| site.planet == **id)
    };
    // The moons of moons are listed last, and no star is one.
    let gone = *bodies.iter().rev().find(bare).expect("a bare moon");
    drop(details);
    for op in [
        Op::AddAnomaly {
            body: gone,
            category: "fx_cat".to_owned(),
        },
        Op::AddDigSite {
            body: gone,
            site_type: "fx_site".to_owned(),
            difficulty: 2,
            days: None,
        },
        Op::AddOrbitalLine {
            system: 313,
            orbit: 9.0,
            around: Some(gone),
        },
    ] {
        session.apply(op).expect("the find");
    }
    let after = keep(&session, 313);
    for kind in [LeftKind::Anomaly, LeftKind::DigSite] {
        assert_eq!(left(&after, kind), left(&before, kind) + 1, "{kind:?}");
    }
    assert_eq!(after.system, before.system);
}
