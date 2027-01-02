//! A key an edit writes where none of the keys the game writes around it stands, in a sample
//! save with those keys taken out: it goes last in its block. The game reads it there, and writes it
//! back in its own place.

use sgf_core::ops::Op;

use crate::common;
use crate::ops_delete_system::open_4_6_edited;
use crate::ops_move_fleet::{DREADNOUGHT, go};
use common::damage::rewrite;
use common::diff::round_trip;
use common::edit::{open_4_5_edited, planet_text, system_text};

/// System 1 without the keys after its belts.
fn without_what_follows_the_belts(gamestate: &mut String) {
    let flags = "\t\tarm=2\n\t\tflags=\n\t\t{\n\t\t\tempire_cluster=62808000\n\t\t\tAI_hub=62808000\n\t\t\tAI_system_3=62808000\n\t\t\tprecursor_inetian=62808000\n\t\t\tresource_region_exotic_gases_rich=62808000\n\t\t}\n\t\tinitializer=\"ai_system_03\"\n";
    rewrite(gamestate, "galactic_object", 1, flags, "");
}

#[test]
fn a_block_goes_last_in_a_system() {
    let mut session = open_4_5_edited(without_what_follows_the_belts);
    let before = system_text(&session, 1);
    let add = Op::AddBelt {
        system: 1,
        kind: "rocky_asteroid_belt".to_owned(),
        radius: 120.0,
    };
    session.apply(add.clone()).expect("adds the belt");
    let belts = "\t\tasteroid_belts=\n\t\t{\n\t\t\t\n\t\t\t{\n\t\t\t\ttype=\"rocky_asteroid_belt\"\n\t\t\t\tinner_radius=120\n\t\t\t}\n \n\t\t}\n";
    let kept = before.strip_suffix("\t}").expect("its close");
    assert_eq!(system_text(&session, 1), format!("{kept}{belts}\t}}"));
    round_trip(open_4_5_edited(without_what_follows_the_belts), add);
}

#[test]
fn two_lists_go_last_in_a_system() {
    let mut session = open_4_6_edited(|gamestate| {
        let around = "\t\tinitializer=\"basic_init_01\"\n\t\tinner_radius=170\n";
        rewrite(gamestate, "galactic_object", 272, around, "");
    });
    let before = system_text(&session, 272);
    session
        .apply(go(DREADNOUGHT, 272, (40.0, -30.5), None))
        .expect("moves the fleet");
    let kept = before.strip_suffix("\t}").expect("its close");
    let presence = "\t\tfleet_presence=\n\t\t{\n\t\t\t146 \n\t\t}\n";
    let auras = "\t\taura_presence=\n\t\t{\n\t\t\t853 \n\t\t}\n";
    assert_eq!(
        system_text(&session, 272),
        format!("{kept}{presence}{auras}\t}}")
    );
}

/// `entity_name` stands after `entity`.
#[test]
fn a_value_goes_last_in_a_planet() {
    let mut session = open_4_5_edited(|gamestate| {
        rewrite(gamestate, "planets", 1, "\t\t\tentity=1\n", "");
    });
    let before = planet_text(&session, 1);
    let give = Op::SetBodyModel {
        body: 1,
        entity: Some("variable_star_entity".to_owned()),
    };
    session.apply(give).expect("gives the model");
    let kept = before.strip_suffix("\t\t}").expect("its close");
    let line = "\t\t\tentity_name=\"variable_star_entity\"\n";
    assert_eq!(planet_text(&session, 1), format!("{kept}{line}\t\t}}"));
}
