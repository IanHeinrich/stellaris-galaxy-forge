//! What the stations of the late sample saves are called, on the real install.

use sgf_core::session::Session;

use crate::common;

const LATE_4_5: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.5-late.sav");
const LATE_4_6: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.6-late.sav");

/// A station that orbits no planet, at an astral rift or in open space, has a `PLANET` variable
/// with no value. The slot is empty, and never the generic word `planet`.
#[test]
fn a_station_that_orbits_no_planet_is_called_a_station() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let shown = |session: &Session, system: u32| -> Vec<String> {
        let details = session.details().expect("the details");
        let raw = details.raw(system).expect("the system");
        let stations = raw.starbases.iter().map(|station| &station.name);
        stations
            .chain(raw.fleets.iter().map(|fleet| &fleet.name))
            .map(|name| gd.loc.resolve_template(name))
            .collect()
    };
    let has = |names: &[String], name: &str| names.iter().any(|shown| shown == name);
    let open = |path: &str| Session::open(path).expect("open the sample");
    let (late, latest) = (open(LATE_4_5), open(LATE_4_6));
    let syrma = shown(&late, 51);
    assert!(has(&syrma, "Station"), "{syrma:?}");
    for system in [188, 504] {
        let names = shown(&latest, system);
        assert!(has(&names, "Research Station"), "{names:?}");
    }
    for session in [&late, &latest] {
        for &system in session.graph().systems.keys() {
            let names = shown(session, system);
            assert!(
                !names.iter().any(|name| name.starts_with("planet ")),
                "{system}: {names:?}"
            );
        }
    }
}
