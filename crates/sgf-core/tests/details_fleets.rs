//! Where the details say a fleet stands, what it heads for, what it orbits, and whether it is
//! a guardian or a station, on the sample saves.
use sgf_core::entity::get_entity;
use sgf_core::entity::views::{EntityAddr, EntityKind};
use sgf_core::format::save::details::HeuristicResolver;
use sgf_core::session::Session;
use sgf_core::views::details::FleetSummary;

use crate::common;
use crate::ops_bodies::{assert_near, at, drawn, move_body};

/// The fleets of system `id` as its details list them.
fn fleets(session: &Session, id: u32) -> Vec<FleetSummary> {
    let details = session.details().expect("build details");
    let system = details.resolve(id, &HeuristicResolver, false);
    system.expect("resolved").fleets_present
}

/// Fleet `fleet` as the details of system `system` list it.
fn fleet(session: &Session, system: u32, fleet: u32) -> FleetSummary {
    let listed = fleets(session, system);
    listed.into_iter().find(|f| f.id == fleet).expect("listed")
}

/// On the 4.4 sample the Ether Drake 242 is parked at planet 1400 of system 74, the Elderly
/// Tiyanki 249 crosses system 110, and the Enigmatic Fortress 228 is a station with no orbit in
/// system 32.
#[test]
fn a_guardian_reads_its_point_its_heading_and_what_it_orbits() {
    let session = common::warmed();
    let drake = fleet(&session, 74, 242);
    assert_eq!(drake.at, Some((44.3288, -46.32215)));
    assert_eq!((drake.heading, drake.orbits), (None, Some(1400)));
    assert!(drake.boss && !drake.station);

    let tiyanki = fleet(&session, 110, 249);
    assert_eq!(tiyanki.at, Some((80.37051, 52.38213)));
    assert_eq!(tiyanki.heading, Some((176.06769, 221.93728)));
    assert_eq!(tiyanki.orbits, None);
    assert!(tiyanki.boss && !tiyanki.station);

    let fortress = fleet(&session, 32, 228);
    assert_eq!(fortress.at, Some((21.66175, -12.493)));
    assert_eq!((fortress.heading, fortress.orbits), (None, None));
    assert!(fortress.boss && fortress.station);
}

/// Every sample writes the flags in another place: 3.4 has `station` on the fleet itself, 4.4
/// in `settings` and 4.5 in `properties`, and all three have `is_boss` in `settings`.
#[test]
fn stations_and_guardians_are_told_apart_in_every_version() {
    let counts = |session: &Session| {
        let details = session.details().expect("build details");
        let raw = session.graph().systems.keys();
        let present: Vec<&FleetSummary> = raw
            .filter_map(|&id| details.raw(id))
            .flat_map(|raw| &raw.fleets)
            .collect();
        let stations = present.iter().filter(|f| f.station).count();
        (stations, present.iter().filter(|f| f.boss).count())
    };
    assert_eq!(counts(&common::open_3_4()), (213, 4));
    assert_eq!(counts(&common::warmed()), (507, 5));
    assert_eq!(counts(&common::open_4_5()), (297, 6));
}

/// A fleet that leaves for another system heads for the edge of the one it is in, and the save
/// writes that point in the direction the other system lies in the galaxy. So a system's axes
/// run as the galaxy's do.
#[test]
fn a_fleet_leaving_its_system_heads_the_way_the_next_one_lies() {
    let session = common::warmed();
    for (id, system, next) in [
        (103, 1, 376),
        (14, 36, 44),
        (801, 537, 733),
        (119, 516, 627),
    ] {
        let (x, y) = fleet(&session, system, id).heading.expect("a heading");
        let node = |id: u32| &session.graph().systems[&id];
        let (dx, dy) = (node(next).x - node(system).x, node(next).y - node(system).y);
        let off = (y.atan2(x) - dy.atan2(dx)).to_degrees();
        assert!(off.abs() < 1e-4, "fleet {id} heads {off} degrees off");
    }
}

/// Fleet 177 is parked at gas giant 832 of system 28 of the 4.5 sample.
#[test]
fn a_parked_fleet_is_read_again_when_its_body_moves() {
    let mut session = common::open_4_5();
    let from_body = |session: &Session| {
        let (x, y) = fleet(session, 28, 177).at.expect("a point");
        let (bx, by) = at(session, 28, 832);
        (x - bx, y - by)
    };
    let before = fleets(&session, 28);
    let offset = from_body(&session);
    let radius = drawn(&session, 28, 832);
    session
        .apply(move_body(28, 832, radius, 10.0))
        .expect("move 832");
    assert_ne!(fleets(&session, 28), before);
    assert_near(from_body(&session), offset, "177 from 832");
    session.undo().expect("undo").expect("an op to undo");
    assert_eq!(fleets(&session, 28), before);
}

/// The Elderly Tiyanki's block without what places it, then with values no version writes.
#[test]
fn a_fleet_that_does_not_say_where_it_is_has_no_point() {
    let edited = |edit: &dyn Fn(&str) -> String| {
        common::open_edited(|text| {
            let table = text.find("\nfleet=\n{\n").expect("the fleets");
            let start = table + text[table..].find("\n\t249=\n\t{\n").expect("fleet 249");
            let end = start + text[start..].find("\n\t}\n").expect("its end");
            let block = edit(&text[start..end]);
            text.replace_range(start..end, &block);
        })
    };
    let bare = |s: &Session| {
        let f = fleet(s, 110, 249);
        (f.at, f.heading, f.orbits)
    };
    let renamed = edited(&|b| {
        b.replace("movement_manager=", "movement_manager_2=")
            .replace("settings=", "settings_2=")
    });
    assert_eq!(bare(&renamed), (None, None, None));
    assert!(!fleet(&renamed, 110, 249).boss);

    let words = edited(&|b| {
        b.replace("x=80.37051", "x=far")
            .replace("x=176.06769", "x=far")
    });
    assert_eq!(bare(&words), (None, None, None));

    let elsewhere = edited(&|b| b.replace("origin=110", "origin=4294967295"));
    assert_eq!(bare(&elsewhere), (None, None, None));

    let unknown_state = edited(&|b| b.replace("state=move_system", "state=move_sideways"));
    assert_eq!(
        bare(&unknown_state),
        (
            Some((80.37051, 52.38213)),
            Some((176.06769, 221.93728)),
            None
        )
    );
}

/// A fleet's page names the system it stands in, and so does a guardian's that is a station. Any
/// other station leaves it to its planet's page or its starbase's.
#[test]
fn a_fleets_page_names_its_system() {
    let session = common::warmed();
    let system = |id: u32| {
        let addr = EntityAddr::new(EntityKind::Fleet, id);
        let view = get_entity(session.doc(), addr, &[]).expect("read the fleet");
        let row = view.overview.iter().find(|f| f.label == "System").cloned();
        row.and_then(|f| f.link)
    };
    assert_eq!(system(249), Some(EntityAddr::new(EntityKind::System, 110)));
    assert_eq!(system(228), Some(EntityAddr::new(EntityKind::System, 32)));
    assert_eq!(system(369), None);
}

/// A fleet between two systems, and one missing in action, say they are in hyperspace. A station
/// says nothing of where it is.
#[test]
fn a_fleet_in_no_system_says_it_is_in_hyperspace() {
    let session = common::warmed();
    let system = |id: u32| {
        let addr = EntityAddr::new(EntityKind::Fleet, id);
        let view = get_entity(session.doc(), addr, &[]).expect("read the fleet");
        let row = view.overview.iter().find(|f| f.label == "System").cloned();
        row.map(|f| (f.value.to_string(), f.link))
    };
    for fleet in [779, 557] {
        assert_eq!(system(fleet), Some(("In hyperspace".to_owned(), None)));
    }
    assert_eq!(system(369), None);
}
