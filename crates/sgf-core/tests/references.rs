//! The reference check: every sample save holds every rule, and a save broken in one place
//! gives the findings of that one rule group and nothing else.

use sgf_core::document::Document;

use crate::common;
use crate::common::references::{
    BROKEN, MISMATCH, added, check, coded, described, entity, finding, patch, section,
};

#[test]
fn every_sample_save_holds_every_rule() {
    for doc in [
        common::load(),
        common::load_4_5(),
        common::load_4_6(),
        common::load_3_4(),
        Document::load(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/issues.sav"
        ))
        .expect("issues.sav"),
    ] {
        assert_eq!(described(&check(doc.original())), Vec::new());
    }
}

#[test]
fn a_gap_in_the_system_ids_is_broken() {
    let mut doc = common::load_4_5();
    let last = entity(&doc, "galactic_object", None, 600);
    patch(
        &mut doc,
        last,
        "storm=4294967295\n\t}",
        "storm=4294967295\n\t}\n\t602=none",
    );
    let counter = section(&doc, "last_created_system");
    patch(&mut doc, counter, "=600", "=602");
    assert_eq!(
        added(&doc),
        [finding(
            BROKEN,
            "galactic_object has no entry for id 601, though it holds ids up to 602.",
            &[]
        )]
    );
}

#[test]
fn a_counter_below_the_highest_system_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let counter = section(&doc, "last_created_system");
    patch(&mut doc, counter, "=600", "=599");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "last_created_system is 599, below the highest system id, 600.",
            &[]
        )]
    );
}

#[test]
fn a_cluster_naming_a_system_that_is_gone_is_broken() {
    let mut doc = common::load_4_5();
    let clusters = section(&doc, "clusters");
    patch(
        &mut doc,
        clusters,
        "\t\t\t12 27 42 43 45",
        "\t\t\t999 12 27 42 43 45",
    );
    assert_eq!(
        added(&doc),
        [finding(
            BROKEN,
            "clusters 3: objects names galactic_object 999, which the save does not hold.",
            &[]
        )]
    );
}

#[test]
fn a_colony_on_a_planet_that_names_no_colony_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let colony = entity(&doc, "colony", None, 0);
    patch(&mut doc, colony, "reference=2\n", "reference=1\n");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "colony 0 stands on planets.planet 1, which names no colony. In the game the stability of colony 0 collapses and it stops working.",
            &[169]
        )]
    );
}

#[test]
fn a_colony_on_a_planet_that_names_another_colony_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let planet = entity(&doc, "planets", Some("planet"), 2);
    patch(&mut doc, planet, "\tcolony=0\n", "\tcolony=1\n");
    assert_eq!(
        coded(&doc, MISMATCH)[0],
        "colony 0 stands on planets.planet 2, which names colony 1 instead."
    );
}

#[test]
fn a_starbase_whose_station_is_gone_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let starbase = entity(&doc, "starbase_mgr", Some("starbases"), 0);
    patch(&mut doc, starbase, "station=0\n", "station=99999\n");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "starbase_mgr.starbases 0: station names ships 99999, which the save does not hold.",
            &[169]
        )]
    );
}

#[test]
fn a_megastructure_its_system_does_not_list_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let row = entity(&doc, "megastructures", None, 1);
    patch(&mut doc, row, "origin=7", "origin=8");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "megastructures 1: coordinate.origin names galactic_object 8, which does not list it in megastructures.",
            &[8]
        )]
    );
}

/// The game keeps the row of a waystation that is gone, with `killed=yes`, and no system lists it.
#[test]
fn a_killed_megastructure_no_system_lists_is_no_mismatch() {
    let mut doc = common::load_4_5();
    let row = entity(&doc, "megastructures", None, 1);
    patch(&mut doc, row, "origin=7", "origin=8");
    let row = entity(&doc, "megastructures", None, 1);
    patch(&mut doc, row, "\t\tplanet=", "\t\tkilled=yes\n\t\tplanet=");
    assert_eq!(added(&doc), []);
}

#[test]
fn a_bypass_its_owner_keeps_and_no_system_lists_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let system = entity(&doc, "galactic_object", None, 24);
    patch(&mut doc, system, "bypasses=\n\t\t{\n\t\t\t1 \n\t\t}\n", "");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "No galactic_object entry lists bypasses 1 in bypasses.",
            &[]
        )]
    );
}

#[test]
fn an_id_held_twice_or_two_live_ids_in_one_slot_are_mismatches() {
    let mut doc = common::load_4_5();
    let tombstone = entity(&doc, "deposit", None, 1);
    patch(&mut doc, tombstone, "1=none", "0=none");
    let leader = entity(&doc, "leaders", None, 285_212_672);
    let text = String::from_utf8(doc.current(leader).expect("bytes").to_vec()).expect("utf-8");
    let copy = format!("{text}\n\t{}", text.replacen("285212672=", "0=", 1));
    doc.replace(leader, copy.into_bytes()).expect("replace");
    assert_eq!(
        added(&doc),
        [
            finding(MISMATCH, "deposit holds id 0 more than once.", &[]),
            finding(
                MISMATCH,
                "leaders holds the live ids 0 and 285212672, which share one slot.",
                &[]
            ),
        ]
    );
}

/// A second live entry one generation on, in the slot of entity `id`.
fn share_slot(doc: &mut Document, table: &str, inner: Option<&str>, id: u64) {
    let first = entity(doc, table, inner, id);
    let text = String::from_utf8(doc.current(first).expect("bytes").to_vec()).expect("utf-8");
    let second = text.replacen(&format!("{id}="), &format!("{}=", id + (1 << 24)), 1);
    doc.replace(first, format!("{text}\n\t{second}").into_bytes())
        .expect("replace");
}

#[test]
fn two_live_ids_in_one_slot_are_broken_in_the_tables_the_game_crashed_on() {
    for (table, inner, id, broken) in [
        ("deposit", None, 440, true),
        ("planets", Some("planet"), 2, true),
        ("megastructures", None, 1, true),
        ("natural_wormholes", None, 1, false),
        ("ambient_object", None, 65, false),
    ] {
        let mut doc = common::load_4_5();
        share_slot(&mut doc, table, inner, id);
        let path = inner.map_or(table.to_owned(), |inner| format!("{table}.{inner}"));
        let expected = format!(
            "{path} holds the live ids {id} and {}, which share one slot.",
            id + (1 << 24)
        );
        let (with, without) = if broken {
            (BROKEN, MISMATCH)
        } else {
            (MISMATCH, BROKEN)
        };
        assert!(coded(&doc, with).contains(&expected), "{table}");
        assert!(!coded(&doc, without).contains(&expected), "{table}");
    }
}

/// Mining station fleet 362 has one ship, 2044.
#[test]
fn a_fleet_whose_every_ship_is_gone_is_broken() {
    let mut doc = common::load_4_5();
    let ship = entity(&doc, "ships", None, 2044);
    doc.replace(ship, b"2044=none".to_vec()).expect("replace");
    assert_eq!(
        added(&doc),
        [finding(
            BROKEN,
            "fleet 362 has no ship left. It names ships 2044, which the save does not hold.",
            &[169]
        )]
    );
}

#[test]
fn a_fleet_that_names_no_ship_is_not_broken() {
    let mut doc = common::load_4_5();
    let fleet = entity(&doc, "fleet", None, 362);
    let text = String::from_utf8(doc.current(fleet).expect("bytes").to_vec()).expect("utf-8");
    let listed = &text[text.find("\t\tships=").expect("ships")..];
    let listed = &listed[..=listed.find('}').expect("a brace")];
    patch(&mut doc, fleet, listed, "\t\tships={ }");
    assert_eq!(coded(&doc, BROKEN), Vec::<String>::new());
}

#[test]
fn a_planet_its_system_does_not_list_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let system = entity(&doc, "galactic_object", None, 4);
    patch(&mut doc, system, "\t\tplanet=617\n", "");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "planets.planet 617: coordinate.origin names galactic_object 4, which does not list it in planet.",
            &[4]
        )]
    );
}

#[test]
fn a_moon_pointed_at_another_planet_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let moon = entity(&doc, "planets", Some("planet"), 3);
    patch(&mut doc, moon, "moon_of=2\n", "moon_of=1\n");
    assert_eq!(
        added(&doc),
        [
            finding(
                MISMATCH,
                "planets.planet 3: moon_of names planets.planet 1, which does not list it in moons.",
                &[169]
            ),
            finding(
                MISMATCH,
                "planets.planet 2: moons names planets.planet 3, whose moon_of names planets.planet 1.",
                &[169]
            ),
        ]
    );
}

#[test]
fn a_deposit_its_planet_does_not_list_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let planet = entity(&doc, "planets", Some("planet"), 2);
    patch(&mut doc, planet, "\t\t\t\t440 441", "\t\t\t\t441");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "deposit 440: deposit_holder names planets.planet 2, which does not list it in deposits.",
            &[169]
        )]
    );
}

#[test]
fn an_idle_fleet_its_system_does_not_list_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let system = entity(&doc, "galactic_object", None, 169);
    patch(&mut doc, system, "\t\t\t0 2 3 362", "\t\t\t0 2 362");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "fleet 3: movement_manager.coordinate.origin names galactic_object 169, which does not list it in fleet_presence.",
            &[169]
        )]
    );
}

#[test]
fn a_ship_its_fleet_does_not_list_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let fleet = entity(&doc, "fleet", None, 3);
    patch(
        &mut doc,
        fleet,
        "ships=\n\t\t{\n\t\t\t3 4 5 ",
        "ships=\n\t\t{\n\t\t\t3 4 ",
    );
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "ships 5: fleet names fleet 3, which does not list it in ships.",
            &[169]
        )]
    );
}

#[test]
fn a_starbase_two_systems_list_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let system = entity(&doc, "galactic_object", None, 9);
    patch(&mut doc, system, "\t\t\t4294967295 \n", "\t\t\t35 \n");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "starbase_mgr.starbases 35 is listed in starbases by galactic_object 8 and galactic_object 9.",
            &[8, 9]
        )]
    );
}

#[test]
fn a_system_list_naming_what_is_gone_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let nebula = doc
        .index()
        .sections_named("nebula")
        .next()
        .expect("a nebula")
        .stmt;
    patch(
        &mut doc,
        nebula,
        "galactic_object=404\n",
        "galactic_object=999\n",
    );
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "nebula 0: galactic_object names galactic_object 999, which the save does not hold.",
            &[]
        )]
    );
}

#[test]
fn a_megastructure_naming_a_bypass_that_is_gone_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let row = entity(&doc, "megastructures", None, 5);
    patch(&mut doc, row, "bypass=2\n", "bypass=99\n");
    assert_eq!(
        added(&doc),
        [
            finding(
                MISMATCH,
                "bypasses 2: owner.id names megastructures 5, whose bypass names bypasses 99.",
                &[48]
            ),
            finding(
                MISMATCH,
                "megastructures 5: bypass names bypasses 99, which the save does not hold.",
                &[48]
            ),
        ]
    );
}

#[test]
fn a_planet_controlled_by_a_country_that_is_gone_is_a_mismatch() {
    let mut doc = common::load_4_5();
    let planet = entity(&doc, "planets", Some("planet"), 0);
    patch(&mut doc, planet, "controller=0\n", "controller=99999\n");
    assert_eq!(
        added(&doc),
        [finding(
            MISMATCH,
            "planets.planet 0: controller names country 99999, which the save does not hold.",
            &[169]
        )]
    );
}

#[test]
fn a_run_of_missing_system_ids_is_one_finding() {
    let mut doc = common::load_4_5();
    let last = entity(&doc, "galactic_object", None, 600);
    patch(
        &mut doc,
        last,
        "storm=4294967295\n\t}",
        "storm=4294967295\n\t}\n\t4294967294=none",
    );
    assert_eq!(
        coded(&doc, BROKEN),
        [
            "galactic_object has no entries for ids 601 to 4294967293, though it holds ids up to 4294967294."
        ]
    );
}
