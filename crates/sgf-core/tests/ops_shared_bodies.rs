//! Megastructures sharing a body on the 4.5 sample, with the install's word on what each type
//! leaves in the op: a delete or a move takes only the flags and model the row leaves and no
//! row left on the body does, the planet's key names the newest row left, and a second orbital
//! is refused. Without the marks a shared body keeps everything.

use sgf_core::entity::views::EntityKind;
use sgf_core::ops::{BodyMarks, MegastructurePlace, NewMegastructure, NewMegastructurePlace, Op};
use sgf_core::session::Session;

use crate::common;
use common::diff::{round_trip, round_trip_step, snapshot_step};
use common::edit::{base_marks, insert_after, megastructure_row, open_4_5_edited};
use common::{assert_refusals, entity_text};

/// Vinh (174), whose planet 517 the rows share, and its planet 516.
const VINH: u32 = 174;
const FURNACE: u32 = 16;
const ORBITAL: u32 = 17;

/// Planet 517 hidden by Arc Furnace 16 and holding minor orbital 17, each with its flags, the
/// key naming the orbital, written last.
fn shared() -> Session {
    shared_and(|_| {})
}

/// [`shared`] with `edit` applied after.
fn shared_and(edit: impl FnOnce(&mut String)) -> Session {
    open_4_5_edited(|text| {
        let planet = "\n\t\t517=\n\t\t{\n";
        insert_after(
            text,
            &[planet, "\t\t\tplanet_orbitals=\n\t\t\t{\n\t\t\t}\n"],
            &format!("\t\t\tmegastructure={ORBITAL}\n"),
        );
        insert_after(
            text,
            &[planet, "\t\t\tflags=\n\t\t\t{\n"],
            "\t\t\t\thas_megastructure=62808000\n\t\t\t\thas_arc_furnace=62808000\n\t\t\t\thas_orbital=62808000\n",
        );
        insert_after(
            text,
            &[planet, "\t\t\tentity=2\n"],
            "\t\t\tentity_name=\"invisible_turret_entity\"\n",
        );
        let tie = "\t\tplanet=517\n";
        megastructure_row(text, FURNACE, "orbital_arc_furnace_4", VINH, tie);
        megastructure_row(text, ORBITAL, "habitat_minor_orbital", VINH, tie);
        edit(text);
    })
}

fn delete(megastructure: u32) -> Op {
    Op::DeleteMegastructure {
        megastructure,
        dismantle: None,
        marks: base_marks(),
    }
}

/// [`delete`] without the marks, as an op sent with no game data.
fn delete_unknown(megastructure: u32) -> Op {
    Op::DeleteMegastructure {
        megastructure,
        dismantle: None,
        marks: BodyMarks::default(),
    }
}

/// The removal of the megastructure [`add`] wrote.
fn remove_added() -> Op {
    Op::RemoveMegastructure {
        megastructure: 18,
        construction: None,
        left_out: 0,
        body_flags: None,
    }
}

fn to_body(megastructure: u32, body: u32) -> Op {
    Op::MoveMegastructure {
        megastructure,
        at: MegastructurePlace::Body { body },
        marks: base_marks(),
    }
}

fn planet(session: &Session, id: u32) -> String {
    entity_text(session, EntityKind::Planet, id)
}

#[track_caller]
fn assert_has(planet: &str, kept: &[&str], gone: &[&str]) {
    for kept in kept {
        assert!(planet.contains(kept), "{kept} stays: {planet}");
    }
    for gone in gone {
        assert!(!planet.contains(gone), "{gone} goes: {planet}");
    }
}

const FURNACE_MARKS: [&str; 3] = [
    "has_megastructure=62808000",
    "has_arc_furnace=62808000",
    "entity_name=\"invisible_turret_entity\"",
];

#[test]
fn a_deleted_orbital_leaves_the_furnace_its_flags_and_the_key() {
    let mut session = shared();
    snapshot_step(&mut session, "orbital_deleted", delete(ORBITAL));
    let shared = planet(&session, 517);
    assert_has(&shared, &FURNACE_MARKS, &["has_orbital"]);
    assert!(shared.contains("\tmegastructure=16\n"), "{shared}");
    round_trip(self::shared(), delete(ORBITAL));
}

#[test]
fn a_deleted_furnace_leaves_the_orbital_its_flag() {
    let mut session = shared();
    snapshot_step(&mut session, "furnace_deleted", delete(FURNACE));
    let shared = planet(&session, 517);
    assert_has(
        &shared,
        &["has_orbital=62808000", "\tmegastructure=17\n"],
        &FURNACE_MARKS,
    );
    round_trip(self::shared(), delete(FURNACE));
}

#[test]
fn a_moved_orbital_takes_only_its_own_flag() {
    let mut session = shared();
    snapshot_step(&mut session, "orbital_moved", to_body(ORBITAL, 516));
    assert_has(
        &planet(&session, 517),
        &[&FURNACE_MARKS[..], &["\tmegastructure=16\n"]].concat(),
        &["has_orbital"],
    );
    assert_has(
        &planet(&session, 516),
        &["has_orbital=62808000", "\tmegastructure=17\n"],
        &[
            "has_megastructure",
            "has_arc_furnace",
            "invisible_turret_entity",
        ],
    );
    round_trip(shared(), to_body(ORBITAL, 516));
}

#[test]
fn a_moved_furnace_takes_its_flags_and_model_and_leaves_the_orbital() {
    let mut session = shared();
    round_trip_step(&mut session, "furnace moved", to_body(FURNACE, 516));
    assert_has(
        &planet(&session, 517),
        &["has_orbital=62808000", "\tmegastructure=17\n"],
        &FURNACE_MARKS,
    );
    assert_has(
        &planet(&session, 516),
        &[&FURNACE_MARKS[..], &["\tmegastructure=16\n"]].concat(),
        &["has_orbital"],
    );
}

fn add(kind: &str, flag: &str) -> Op {
    add_at(517, kind, flag)
}

fn add_at(body: u32, kind: &str, flag: &str) -> Op {
    Op::AddMegastructure {
        system: VINH,
        spec: NewMegastructure {
            kind: kind.to_owned(),
            at: NewMegastructurePlace::Body {
                body,
                body_flags: vec![flag.to_owned()],
                star_only: false,
            },
            ..NewMegastructure::default()
        },
    }
}

/// A body takes any megastructure beside the two it holds but a second orbital, which the
/// game keeps to one a body, whether added or moved there.
#[test]
fn a_second_orbital_is_refused_and_anything_else_shares() {
    let mut session = shared_and(|text| {
        megastructure_row(text, 18, "habitat_minor_orbital", VINH, "\t\tplanet=516\n");
    });
    assert_refusals(
        &mut session,
        [
            (
                add("habitat_major_orbital", "has_orbital"),
                "a habitat_major_orbital cannot be added there: Vinh III #517 already has an orbital",
            ),
            (
                to_body(18, 517),
                "megastructure 18 cannot be moved: Vinh III #517 already has an orbital",
            ),
        ],
    );
    round_trip_step(
        &mut session,
        "a think tank",
        add("think_tank_3", "has_megastructure"),
    );
    let shared = planet(&session, 517);
    assert!(shared.contains("\tmegastructure=19\n"), "{shared}");
}

/// Without the marks a shared body keeps every flag and the model, and nothing moves onto it or
/// off it.
#[test]
fn without_the_marks_a_shared_body_keeps_everything() {
    let mut session = shared();
    session.apply(delete_unknown(ORBITAL)).expect("the orbital");
    assert_has(
        &planet(&session, 517),
        &[
            &FURNACE_MARKS[..],
            &["has_orbital=62808000", "\tmegastructure=16\n"],
        ]
        .concat(),
        &[],
    );
    let unknown = |megastructure, body| Op::MoveMegastructure {
        megastructure,
        at: MegastructurePlace::Body { body },
        marks: BodyMarks::default(),
    };
    let mut session = shared_and(|text| {
        megastructure_row(text, 18, "think_tank_3", VINH, "\t\tplanet=516\n");
    });
    let why = "without the game data Galaxy Forge can't tell which flags are whose";
    assert_refusals(
        &mut session,
        [
            (
                unknown(FURNACE, 516),
                &format!(
                    "megastructure 16 cannot be moved: Vinh II #516 already has megastructure 18, and {why}"
                )[..],
            ),
            (
                unknown(18, 517),
                &format!(
                    "megastructure 18 cannot be moved: Vinh III #517 already has megastructure 17, and {why}"
                )[..],
            ),
        ],
    );
}

/// A flag no type of the rows sets, such as one a scripted effect left, stays on a shared body.
#[test]
fn a_flag_the_deleted_row_does_not_set_stays() {
    let mut session = shared_and(|text| {
        insert_after(
            text,
            &["\n\t\t517=\n\t\t{\n", "\t\t\tflags=\n\t\t\t{\n"],
            "\t\t\t\truined_orbital_ring_planet=62808000\n",
        );
    });
    session.apply(delete(ORBITAL)).expect("the orbital");
    let shared = planet(&session, 517);
    assert_has(
        &shared,
        &["ruined_orbital_ring_planet=62808000"],
        &["has_orbital"],
    );
}

/// An add writes no flag the body has already, and its removal takes back only what the
/// megastructures left on the body don't need.
#[test]
fn an_add_beside_an_orbital_writes_and_takes_back_only_its_own_flags() {
    let mut session = shared();
    session.apply(delete(FURNACE)).expect("the furnace");
    let before = common::current(&session);
    session
        .apply(add("think_tank_3", "has_megastructure"))
        .expect("a think tank beside the orbital");
    let shared = planet(&session, 517);
    assert_eq!(shared.matches("has_megastructure=").count(), 1, "{shared}");
    session.apply(remove_added()).expect("the removal");
    assert_eq!(common::current(&session), before);

    let mut session = self::shared();
    session
        .apply(add("think_tank_3", "has_megastructure"))
        .expect("a think tank beside the furnace");
    let held = planet(&session, 517);
    assert_eq!(held.matches("has_megastructure=").count(), 1, "{held}");
    session.apply(remove_added()).expect("the removal");
    assert!(planet(&session, 517).contains("has_megastructure=62808000"));
}

/// Of two think tanks added to planet 516, only the first writes `has_megastructure`, and the
/// second keeps it once the first is deleted.
#[test]
fn a_flag_an_add_wrote_stays_for_a_row_added_after_it() {
    let mut session = shared();
    let first = session
        .apply(add_at(516, "think_tank_3", "has_megastructure"))
        .expect("the first think tank");
    let [first] = first.created.megastructures[..] else {
        panic!("one row: {:?}", first.created);
    };
    session
        .apply(add_at(516, "think_tank_3", "has_megastructure"))
        .expect("the second think tank");
    session.apply(delete(first)).expect("the first deleted");
    let planet = planet(&session, 516);
    assert_eq!(planet.matches("has_megastructure=").count(), 1, "{planet}");
}
