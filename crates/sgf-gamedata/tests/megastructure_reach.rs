//! What the install says decides which megastructures keep their planet in its system and which
//! bypasses are gateways: on hand-written types, and on the real install with a late save.

use std::collections::BTreeSet;

use crate::common;
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_gamedata::registries::megastructure_offers::Offer;
use sgf_gamedata::registries::megastructures::{Placement, Unsupported};
use sgf_gamedata::{GameData, RegistryKind};

const LATE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.6-late.sav");

/// A bypass type to each of `connections`, whether it is always open and where it leads, with a
/// megastructure that stands for it.
fn bypasses(connections: &[(&str, &str, &str)]) -> [String; 2] {
    connections
        .iter()
        .map(|(key, open, leads)| {
            [
                format!("{key} = {{ always_active = {open} connection_type = {leads} }}\n"),
                format!("{key}_gate = {{ build_type = outside_gravity_well bypass_type = {key} potential = {{ always = no }} }}\n"),
            ]
        })
        .fold([String::new(), String::new()], |[a, b], [c, d]| {
            [a + &c, b + &d]
        })
}

fn gateways(gd: &GameData) -> Vec<&str> {
    let gateways = gd.bypasses.iter().filter(|def| def.gateway);
    gateways.map(|def| def.key.as_str()).collect()
}

/// Whether the add dialog offers type `key` at a point of its own.
fn placed_free(gd: &GameData, key: &str) -> bool {
    let def = gd.megastructures.get(key).expect("the type");
    let free = Placement::Free {
        outside_gravity_well: true,
    };
    def.placement == free && def.offer == Offer::Offered
}

/// A gateway leads to any other, or to one other once it is opened. A wormhole leads to one other
/// too, but is always open. A reload of the bypasses alone decides again.
#[test]
fn where_a_bypass_leads_says_whether_it_is_a_gateway() {
    let [types, structures] = bypasses(&[
        ("fx_any", "no", "any_other"),
        ("fx_pair", "no", "one_to_one"),
        ("fx_hole", "yes", "one_to_one"),
        ("fx_script", "no", "scripted_connection"),
    ]);
    let (dir, gd) = common::hand_written(&[
        ("common/bypass/fx.txt", &types),
        ("common/megastructures/fx.txt", &structures),
    ]);
    assert_eq!(gateways(&gd), ["fx_any", "fx_pair"]);
    for (key, placed) in [
        ("fx_any_gate", true),
        ("fx_pair_gate", true),
        ("fx_hole_gate", false),
        ("fx_script_gate", false),
    ] {
        assert_eq!(placed_free(&gd, key), placed, "{key}");
    }

    let [types, _] = bypasses(&[
        ("fx_any", "no", "any_other"),
        ("fx_pair", "yes", "one_to_one"),
        ("fx_hole", "no", "one_to_one"),
        ("fx_script", "no", "scripted_connection"),
    ]);
    let file = dir.path().join("install/common/bypass/fx.txt");
    std::fs::write(file, types).expect("write the bypasses");
    let (gd, _) = gd.rebuild(&BTreeSet::from([RegistryKind::Bypasses]));
    assert_eq!(gateways(&gd), ["fx_any", "fx_hole"]);
    assert!(placed_free(&gd, "fx_hole_gate"));
    let pair = gd.megastructures.get("fx_pair_gate").expect("the type");
    assert_eq!(
        pair.placement,
        Placement::Unsupported {
            why: Unsupported::Bypass {
                bypass: "fx_pair".to_owned()
            }
        }
    );
}

/// The base game's types that keep their planet in its system. Every other type at a planet goes
/// with it. The Shroud Seal has no planet.
#[test]
fn the_installs_arc_furnaces_work_on_their_whole_system() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let types = gd.megastructures.iter();
    let wide: BTreeSet<&str> = types
        .filter(|def| def.construction.reaches_system())
        .map(|def| def.key.as_str())
        .collect();
    let expected = [
        "orbital_arc_furnace_1",
        "orbital_arc_furnace_2",
        "orbital_arc_furnace_3",
        "orbital_arc_furnace_4",
        "orbital_arc_furnace_restored",
        "shroud_seal",
    ];
    assert_eq!(wide, BTreeSet::from(expected));
    assert_eq!(gateways(gd), ["gateway", "gateway_ness"]);
    for key in ["gateway_ness_ruined", "gateway_ness_restored"] {
        assert!(placed_free(gd, key), "{key}");
    }
}

/// Planet 951 of system 53 has Arc Furnace 83, and planet 2136 of system 188 Grand Archive 64.
#[test]
fn a_late_saves_arc_furnace_keeps_its_planet_and_its_grand_archive_does_not() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let mut session = Session::open(LATE).expect("open the late sample");
    GameData::fit(Some(gd), &mut session);
    let to = |body, to| Op::MoveBodyToSystem { body, to, at: None };
    let refused = session.check_op(&to(951, 188)).map(|why| why.to_string());
    assert!(
        refused
            .as_ref()
            .is_some_and(|why| why.contains("#83 there works on its whole system")),
        "{refused:?}"
    );
    let moved = session
        .apply(to(2136, 53))
        .expect("move the archive's planet");
    let description = moved.entry.description.to_string();
    assert!(description.contains("1 megastructure"), "{description}");
}
