//! The planet a fleet's order is aimed at, copied from each sample save's own text. A survey or a
//! build names it in `deposit_holder`, a scripted order in `target`.

use sgf_core::document::Document;
use sgf_core::entity::{EntityAddr, EntityKind, get_entity};

use crate::common;

#[track_caller]
fn check(doc: &Document, fleet: u32, order: &str, planet: u32) {
    let view = get_entity(doc, EntityAddr::new(EntityKind::Fleet, fleet), &[])
        .unwrap_or_else(|e| panic!("fleet {fleet}: {e}"));
    let row = view
        .overview
        .iter()
        .find(|row| row.label == "Order")
        .unwrap_or_else(|| panic!("fleet {fleet} has no Order row"));
    assert_eq!(row.value, order, "fleet {fleet}'s order");
    assert_eq!(
        row.link,
        Some(EntityAddr::new(EntityKind::Planet, planet)),
        "fleet {fleet}'s target"
    );
}

#[test]
fn a_survey_and_a_build_name_the_planet_they_are_at() {
    let doc = common::load();
    check(&doc, 5, "survey_planet_order", 7163);
    check(&doc, 6, "build_orbital_station_order", 4955);
    check(&common::load_4_5(), 1, "survey_planet_order", 1122);
}

#[test]
fn a_scripted_order_names_the_planet_it_is_at() {
    let doc = common::load_4_5();
    check(&doc, 8, "scripted_fleet_order", 1896);
    check(&doc, 10, "scripted_fleet_order", 717);
}
