//! The ring op on the 4.5 sample: the diff each change produces is snapshotted, the
//! details read the ring back in place, and undo puts the original bytes back.

use sgf_core::entity::EntityKind;
use sgf_core::ops::Op;
use sgf_core::projections::galaxy::LocalisedNames;
use sgf_core::session::Session;

use crate::common;
use common::open_4_5;

fn set(planet: u32, ring: bool) -> Op {
    Op::SetBodyRing { body: planet, ring }
}

/// Whether system 1's `planet` has a ring, as the details built before the edit read it.
fn ring(session: &Session, planet: u32) -> bool {
    let details = session.built_details().expect("the details kept");
    let system = details.raw(1).expect("system 1's details");
    let body = system.planets.iter().find(|p| p.id == planet);
    body.expect("the planet").ring
}

/// Planet `id`'s `binary_flags`, as the session's bytes now hold it.
fn flags(session: &Session, id: u32) -> Option<String> {
    const KEY: &str = "\n\t\t\tbinary_flags=";
    let entity = common::entity_text(session, EntityKind::Planet, id);
    let at = entity.find(KEY)? + KEY.len();
    Some(entity[at..].lines().next().unwrap_or_default().to_owned())
}

/// Round-trip and snapshot `ring` on system 1's `planet`, with the details built first, and
/// check they read it back without being built again, through undo and redo too.
fn change(planet: u32, on: bool, snapshot: &str) -> Session {
    let mut session = open_4_5();
    session.warm_details().expect("build details");
    let step = common::field_step(&mut session, snapshot, set(planet, on), |s| ring(s, planet));
    assert_eq!((step.before, step.after), (!on, on), "{snapshot}");
    assert_eq!(step.result.details_stale, [1]);
    assert!(!step.result.reclassifies);
    session
}

/// Barren 585 writes no `binary_flags`, so the statement is new.
#[test]
fn a_planet_without_flags_is_given_a_ring() {
    let session = change(585, true, "ring_on_bare_planet_4_5");
    assert_eq!(flags(&session, 585).as_deref(), Some("320"));
}

/// Gas giant 589 holds 320, so taking its ring leaves only 64 and the statement goes.
#[test]
fn a_ring_is_taken_off_and_the_statement_goes() {
    let mut session = change(589, false, "ring_off_4_5");
    assert_eq!(flags(&session, 589), None);

    let result = session.apply(set(589, true)).expect("give the ring back");
    assert_eq!(
        result.entry.description.to_string(),
        "Gave Xu Nur IV #589 a ring"
    );
    assert_eq!(flags(&session, 589).as_deref(), Some("320"));
}

/// Planet 8 is a moon of planet 6, and moon 586 holds 576, the moon bit beside 64: no save
/// or vanilla initializer writes a ringed moon.
#[test]
fn a_ring_is_refused_for_an_unknown_planet_a_moon_or_no_change() {
    let mut session = open_4_5();
    let refusals = [
        (set(99_999, true), "Planet #99999 doesn't exist."),
        (
            set(589, true),
            "There's already a ring round Xu Nur IV #589.",
        ),
        (set(585, false), "There's no ring round Xu Nur I #585."),
        (set(8, true), "Can't give a moon a ring."),
        (set(586, true), "Can't give a moon a ring."),
    ];
    common::assert_refusals(&mut session, refusals);
}

#[test]
fn a_ring_names_the_planet_as_the_install_does() {
    let mut session = open_4_5();
    let installed = LocalisedNames::new(|key| Some(key.to_owned()));
    let mut described = |text: &'static str| {
        session.set_names(installed.clone().with_format(move |_| text.to_owned()));
        let op = set(585, true);
        session.describe_op(&op).expect("a description").to_string()
    };
    assert_eq!(described("C'Knoor"), "Gave C'Knoor #585 a ring");
    // One the install's text leaves unreadable goes by what the save holds.
    assert_eq!(
        described("HUMAN2_PLANET_CKnoor"),
        "Gave Xu Nur I #585 a ring"
    );
}
