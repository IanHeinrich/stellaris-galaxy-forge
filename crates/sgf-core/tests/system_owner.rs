//! Who owns a save's systems: the first starbase's owner before the sector's, read again
//! after an edit of the countries, the sectors, the starbases or their stations.

use std::collections::BTreeMap;

use sgf_core::entity::views::EntityKind;
use sgf_core::format::save::details::DetailsProjection;
use sgf_core::message::Message;
use sgf_core::ops::{Op, OpError};
use sgf_core::session::Session;

use crate::common;
use crate::ops_set_system_owner::hand;
use common::edit::replace_once;
use common::{entity_text, open, open_4_6, open_edited, reprojected, warm};

/// Roschon, of country 3 and its sector 3, whose first starbase 71 has station ship 2564 in
/// fleet 16777822.
const ROSCHON: u32 = 718;
const STARBASE: u32 = 71;
const STATION: u32 = 2564;
const FLEET: u32 = 16_777_822;
const HOLDER: u32 = 3;
const RECEIVER: u32 = 1;
/// The first fleet country 1 lists.
const RECEIVERS_FLEET: u32 = 4;

/// The line of `owned_fleets` that lists `fleet`, with its braces.
fn listing(fleet: u32) -> String {
    format!("\n\t\t\t\t{{\n\t\t\t\t\tfleet={fleet}\n\t\t\t\t}}\n")
}

/// The 4.4 sample with `from` made `to` in one of its entities.
fn with_entity(gamestate: &mut String, (kind, id): (EntityKind, u32), from: &str, to: &str) {
    let text = entity_text(&open(), kind, id);
    let mut edited = text.clone();
    replace_once(&mut edited, from, to);
    replace_once(gamestate, &text, &edited);
}

fn owner(session: &Session, system: u32) -> Option<u32> {
    session.graph().systems[&system].owner
}

/// Each country's `system_count`.
fn counts(session: &Session) -> BTreeMap<u32, u32> {
    let countries = &session.graph().countries;
    countries.iter().map(|c| (c.id, c.system_count)).collect()
}

/// Every system's owner and every country's count are what opening the bytes would give.
#[track_caller]
fn assert_fresh(session: &Session) {
    let fresh = reprojected(session);
    for (id, system) in &fresh.systems {
        assert_eq!(owner(session, *id), system.owner, "system {id}");
    }
    let fresh = fresh.countries.iter().map(|c| (c.id, c.system_count));
    assert_eq!(counts(session), fresh.collect());
}

#[test]
fn a_system_belongs_to_its_starbases_owner_before_its_sectors() {
    let session = open_edited(|gamestate| {
        replace_once(gamestate, &listing(FLEET), "\n");
        let country = gamestate.find("\ncountry=\n{\n").expect("the countries");
        let first = listing(RECEIVERS_FLEET);
        let at = country + gamestate[country..].find(&first).expect("fleet 4") + first.len();
        gamestate.insert_str(at, &format!(" {}", listing(FLEET)));
    });
    assert_eq!(owner(&session, ROSCHON), Some(RECEIVER));
}

#[test]
fn a_station_fleet_changing_hands_takes_its_system_along() {
    let mut session = warm(open());
    let before = counts(&session);
    assert_eq!(owner(&session, ROSCHON), Some(HOLDER));

    let result = session
        .apply(hand(ROSCHON, RECEIVER))
        .expect("hand it over");
    let handed = |session: &Session| {
        assert_eq!(owner(session, ROSCHON), Some(RECEIVER));
        assert_eq!(counts(session)[&HOLDER], before[&HOLDER] - 1);
        assert_eq!(counts(session)[&RECEIVER], before[&RECEIVER] + 1);
        assert_fresh(session);
        assert_eq!(station_owners(session), (Some(RECEIVER), Some(RECEIVER)));
    };
    handed(&session);
    assert_eq!(result.touched, [ROSCHON]);
    assert_eq!(result.details_stale, [ROSCHON]);
    let delta = session.edit_result(result).delta;
    let owners: Vec<_> = delta.systems.iter().map(|s| (s.id, s.owner)).collect();
    assert_eq!(owners, [(ROSCHON, Some(RECEIVER))]);

    session.undo().expect("undo").expect("an edit");
    assert_eq!(owner(&session, ROSCHON), Some(HOLDER));
    assert_eq!(counts(&session), before);
    assert_eq!(station_owners(&session), (Some(HOLDER), Some(HOLDER)));
    session.redo().expect("redo").expect("an edit");
    handed(&session);
}

/// A batch rolls back whole: a member that handed Roschon over leaves nothing behind when the
/// next is refused.
#[test]
fn a_refused_batch_leaves_every_owner_as_it_was() {
    let mut session = warm(open());
    let refused = Op::RenameEmpire {
        country: u32::MAX,
        name: "Nobody".to_owned(),
        value: None,
        custom_name: true,
    };
    let error = session
        .apply(Op::Batch {
            description: Message::new("ops.deleted").arg("what", "nothing"),
            ops: vec![hand(ROSCHON, RECEIVER), refused],
        })
        .expect_err("the second member is refused");
    assert!(
        matches!(error, OpError::UnknownCountry(u32::MAX)),
        "{error}"
    );

    let fresh = warm(open());
    assert_eq!(owner(&session, ROSCHON), Some(HOLDER));
    assert_eq!(counts(&session), counts(&fresh));
    assert_fresh(&session);
    // The details as they stand, and as they build again from the document rolled back.
    let expected = fresh.details().expect("details");
    let standing = session.details().expect("details");
    let rebuilt = DetailsProjection::build(session.doc(), session.graph(), Default::default());
    let rebuilt = rebuilt.expect("details");
    for id in fresh.graph().systems.keys() {
        assert_eq!(standing.raw(*id), expected.raw(*id), "system {id}");
    }
    assert_eq!(rebuilt.raw(ROSCHON), expected.raw(ROSCHON));
}

/// The owner Roschon's details give its first starbase, and its station fleet.
fn station_owners(session: &Session) -> (Option<u32>, Option<u32>) {
    let details = session.details().expect("details");
    let raw = details.raw(ROSCHON).expect("Roschon");
    let fleet = raw.fleets.iter().find(|f| f.id == FLEET);
    (raw.starbases[0].owner, fleet.expect("the station").owner)
}

/// With its station in no country's fleets, Roschon follows its sector, whose other systems
/// stay with their starbases.
#[test]
fn a_system_whose_station_nobody_lists_is_its_sectors_owners() {
    let unlisted = open_edited(|gamestate| replace_once(gamestate, &listing(FLEET), "\n"));
    assert_eq!(owner(&unlisted, ROSCHON), Some(HOLDER));

    let sector = (EntityKind::Sector, HOLDER);
    let session = open_edited(|gamestate| {
        with_entity(gamestate, sector, "\towner=3\n", "\towner=1\n");
        replace_once(gamestate, &listing(FLEET), "\n");
    });
    assert_eq!(owner(&session, ROSCHON), Some(RECEIVER));
    assert_eq!(owner(&session, 189), Some(HOLDER));
}

#[test]
fn a_system_is_its_stations_fleets_owners_and_without_a_starbase_its_sectors() {
    let ship = (EntityKind::Ship, STATION);
    let from = format!("\n\t\tfleet={FLEET}\n");
    let to = format!("\n\t\tfleet={RECEIVERS_FLEET}\n");
    let session = warm(open_edited(|gamestate| {
        with_entity(gamestate, ship, &from, &to);
    }));
    assert_eq!(owner(&session, ROSCHON), Some(RECEIVER));
    assert_eq!(station_owners(&session), (Some(RECEIVER), Some(HOLDER)));

    let session = warm(open_edited(|gamestate| {
        with_entity(gamestate, ship, &from, &to);
        let starbase = entity_text(&open(), EntityKind::Starbase, STARBASE);
        replace_once(gamestate, &starbase, &format!("{STARBASE}=none"));
    }));
    assert_eq!(owner(&session, ROSCHON), Some(HOLDER), "the sector's");
    let details = session.details().expect("details");
    assert!(details.raw(ROSCHON).expect("Roschon").starbases.is_empty());
}

#[test]
fn deleting_an_owned_system_leaves_one_fewer_in_its_owners_count() {
    let mut session = open_4_6();
    let system = 478;
    let owner = owner(&session, system).expect("an owned system");
    let before = counts(&session);
    session.apply(Op::DeleteSystem { system }).expect("delete");
    assert_eq!(counts(&session)[&owner], before[&owner] - 1);
    session.undo().expect("undo").expect("an edit");
    assert_eq!(counts(&session), before);
    assert_fresh(&session);
}
