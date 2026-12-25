//! The ids an edit says it created. Each is written out here as the file gives it: a planet
//! takes the lowest dead slot one generation on, else the slot past the highest; a
//! megastructure always takes the slot past the highest; a system the id past the last.

use sgf_core::format::scenario::placed::{ambient_object_id, ruin_id};
use sgf_core::message::Message;
use sgf_core::ops::{
    HabitatOrbital, MegastructurePlace, MoonSpec, NewBody, NewMegastructure, NewMoon, Op,
};
use sgf_core::session::{Created, Session};
use sgf_core::views::{DocumentKind, OrbitPlacement};

use crate::common;
use common::edit::{ALARI, system_text};
use common::examples::{self, one_of_each, sol_habitat, sol_nexus, sol_shipyard};
use common::open_4_5;

/// The 4.5 sample's one dead planet slot, `57=none`, one generation on.
const DEAD_SLOT: u32 = 57 | 1 << 24;
/// The slot past the 4.5 sample's highest planet, 6374.
const NEXT_PLANET: u32 = 6375;
/// The slot past the 4.5 sample's highest megastructure, 15. Its dead ones, 14 and 15, are
/// never taken.
const NEXT_MEGASTRUCTURE: u32 = 16;
/// The 4.4 sample has 791 systems, 0 to 790, and 8403 planets, 0 to 8402, none dead.
const NEXT_SYSTEM_4_4: u32 = 791;
const NEXT_PLANET_4_4: u32 = 8403;

fn planets(ids: impl IntoIterator<Item = u32>) -> Created {
    Created {
        planets: ids.into_iter().collect(),
        ..Created::default()
    }
}

fn megastructures(ids: impl IntoIterator<Item = u32>) -> Created {
    Created {
        megastructures: ids.into_iter().collect(),
        ..Created::default()
    }
}

fn systems(ids: impl IntoIterator<Item = u32>) -> Created {
    Created {
        systems: ids.into_iter().collect(),
        ..Created::default()
    }
}

/// What the example of op `name` creates on a document of `kind`.
fn created_by(name: &str, kind: DocumentKind) -> Created {
    use DocumentKind::{Save, Scenario};
    match (name, kind) {
        // Dorellion's star, its six planets and the two moons of its fourth.
        ("AddSystemFromSpec", Save) => Created {
            systems: vec![NEXT_SYSTEM_4_4],
            planets: (NEXT_PLANET_4_4..NEXT_PLANET_4_4 + 9).collect(),
            ..Created::default()
        },
        // The star and three planets, in the slots the nine bodies before them gave back.
        ("ReplaceSystemFromSpec", Save) => planets(NEXT_PLANET_4_4..NEXT_PLANET_4_4 + 4),
        ("AddBody" | "AddHabitat" | "AddSpawnedPlanet", Save) => planets([DEAD_SLOT]),
        // Three segments of the finished section and three of the damaged one, and the rows of
        // the frame and the ruin.
        ("AddRingWorld", Save) => Created {
            planets: std::iter::once(DEAD_SLOT)
                .chain(NEXT_PLANET..NEXT_PLANET + 5)
                .collect(),
            megastructures: vec![NEXT_MEGASTRUCTURE, NEXT_MEGASTRUCTURE + 1],
            ..Created::default()
        },
        ("AddMegastructure", Save) => megastructures([NEXT_MEGASTRUCTURE]),
        // The fixture's systems are 0 to 13, and system 10 has no `effect` block.
        ("AddMegastructure", Scenario) => megastructures(ruin_id(10, 0)),
        ("AddAmbientObject", Scenario) => Created {
            ambient_objects: ambient_object_id(10, 0).into_iter().collect(),
            ..Created::default()
        },
        ("AddSystem", Scenario) => systems([14]),
        ("AddSystems", Scenario) => systems([20, 21]),
        _ => Created::default(),
    }
}

/// Apply `op`, which creates `expected`; its undo reports nothing and its redo the same.
fn assert_creates(session: &mut Session, name: &str, op: Op, expected: &Created) {
    let applied = session
        .apply_inverse(op)
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(&applied.created, expected, "{name}: the apply");
    let undone = session.undo().expect("undo").expect("an op to undo");
    assert_eq!(undone.created, Created::default(), "{name}: the undo");
    let redone = session.redo().expect("redo").expect("an op to redo");
    assert_eq!(&redone.created, expected, "{name}: the redo");
}

/// Every op says exactly what it created, and one that creates no system, planet,
/// megastructure or ambient object says nothing.
#[test]
fn every_op_reports_exactly_the_ids_it_created() {
    for example in one_of_each() {
        let name = example.name();
        if let Some(op) = example.save {
            let expected = created_by(name, DocumentKind::Save);
            assert_creates(&mut (example.open_save)(), name, op, &expected);
        }
        if let Some(op) = example.scenario {
            let expected = created_by(name, DocumentKind::Scenario);
            assert_creates(&mut examples::scenario(), name, op, &expected);
        }
    }
}

/// A planet comes before its moons, which take the slots after its own.
#[test]
fn a_planet_with_moons_reports_itself_and_then_them() {
    let moon = |angle: f64| NewMoon {
        spec: MoonSpec {
            class: "pc_frozen".to_owned(),
            size: 6,
            ..MoonSpec::default()
        },
        at: OrbitPlacement {
            radius: 12.0,
            angle,
        },
    };
    let mut session = open_4_5();
    let op = Op::AddBody {
        system: 408,
        spec: NewBody {
            class: "pc_barren".to_owned(),
            size: 10,
            moons: vec![moon(0.0), moon(180.0)],
            ..NewBody::default()
        },
        at: OrbitPlacement {
            radius: 45.0,
            angle: 300.0,
        },
    };
    let expected = [DEAD_SLOT, NEXT_PLANET, NEXT_PLANET + 1];
    assert_creates(&mut session, "AddBody", op, &planets(expected));
    let system = system_text(&session, 408);
    let listed = expected.map(|id| format!("\t\tplanet={id}\n")).concat();
    assert!(system.contains(&listed), "{system}");
}

/// The orbital a restored habitat leaves counts beside the habitat, and the ring a shipyard's
/// completion spawns beside the shipyard.
#[test]
fn an_add_of_two_kinds_reports_both() {
    let Op::AddHabitat { body, mut habitat } = sol_habitat() else {
        unreachable!("sol_habitat adds a habitat");
    };
    habitat.orbital = Some(HabitatOrbital {
        kind: "habitat_major_orbital".to_owned(),
        owner: Some(0),
        culture: None,
        name: None,
        system_name: None,
    });
    let both = Created {
        planets: vec![DEAD_SLOT],
        megastructures: vec![NEXT_MEGASTRUCTURE],
        ..Created::default()
    };
    let restored = Op::AddHabitat { body, habitat };
    assert_creates(&mut open_4_5(), "AddHabitat", restored, &both);
    assert_creates(&mut open_4_5(), "AddMegastructure", sol_shipyard(), &both);
}

/// A batch reports what each member created, in the members' order.
#[test]
fn a_batch_reports_what_its_members_created_in_turn() {
    let gateway = Op::AddMegastructure {
        system: ALARI,
        spec: NewMegastructure {
            kind: "gateway_ruined".to_owned(),
            at: MegastructurePlace::Free { x: 0.0, y: -260.0 }.into(),
            ..NewMegastructure::default()
        },
    };
    let batch = Op::Batch {
        description: Message::new("ops.moved").arg("what", "four adds and a belt"),
        ops: vec![
            sol_nexus(),
            sol_habitat(),
            Op::RemoveBelt {
                system: examples::CHORS_COMPASS,
                index: 0,
            },
            gateway,
            examples::meissa_v(),
        ],
    };
    let expected = Created {
        planets: vec![DEAD_SLOT, NEXT_PLANET],
        megastructures: vec![NEXT_MEGASTRUCTURE, NEXT_MEGASTRUCTURE + 1],
        ..Created::default()
    };
    assert_creates(&mut open_4_5(), "Batch", batch, &expected);
}
