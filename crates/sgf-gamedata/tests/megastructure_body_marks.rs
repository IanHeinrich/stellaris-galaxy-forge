//! What each megastructure type leaves on its body, for the session: the flags its build
//! chain's completions set there and the Arc Furnace's model, on a hand-written install and
//! on the real one when this machine has it.

use crate::common;

use sgf_core::ops::BodyMarks;
use sgf_gamedata::construction::body_marks::body_marks;

#[track_caller]
fn assert_leaves(marks: &BodyMarks, kind: &str, flags: &[&str], model: bool) {
    let own = marks.of(kind).unwrap_or_else(|| panic!("{kind}"));
    let body_flags = [
        "has_megastructure",
        "has_arc_furnace",
        "has_orbital",
        "ruined_orbital_ring_planet",
    ];
    let left: Vec<&str> = body_flags
        .into_iter()
        .filter(|flag| own.flags.iter().any(|set| set == flag))
        .collect();
    let want: Vec<&str> = body_flags
        .into_iter()
        .filter(|flag| flags.contains(flag))
        .collect();
    assert_eq!(left, want, "{kind}");
    assert_eq!(own.furnace_model, model, "{kind}");
}

/// A furnace's later stage leaves what its first stage set, a restored furnace the model it
/// sets without the flag, and an orbital the carrier flag its completion sets.
#[test]
fn a_type_leaves_what_its_build_chain_sets_on_its_body() {
    let (_dir, gd) = common::hand_written(&[(
        "common/megastructures/fx.txt",
        "fx_furnace_1 = {
	on_build_complete = {
		fromfrom.planet = {
			set_planet_flag = has_megastructure
			set_planet_flag = has_arc_furnace
			set_planet_entity = { entity = invisible_turret_entity }
		}
	}
}
fx_furnace_2 = {
	upgrade_from = { fx_furnace_1 }
}
fx_furnace_destroyed = {
}
fx_furnace_restored = {
	upgrade_from = { fx_furnace_destroyed }
	on_build_complete = {
		fromfrom.planet = { set_planet_entity = { entity = invisible_turret_entity } }
	}
}
fx_orbital = {
	on_build_complete = {
		fromfrom.planet = { set_carrier_flag = has_orbital }
	}
}
fx_ruined_ring = {
	is_ruined_orbital_ring = yes
}
",
    )]);
    let marks = body_marks(
        &gd,
        [
            "fx_furnace_1",
            "fx_furnace_2",
            "fx_furnace_restored",
            "fx_orbital",
            "fx_ruined_ring",
            "fx_not_defined",
        ],
    );
    let furnace = ["has_megastructure", "has_arc_furnace"];
    assert_leaves(&marks, "fx_furnace_1", &furnace, true);
    assert_leaves(&marks, "fx_furnace_2", &furnace, true);
    assert_leaves(&marks, "fx_furnace_restored", &[], true);
    assert_leaves(&marks, "fx_orbital", &["has_orbital"], false);
    assert_leaves(
        &marks,
        "fx_ruined_ring",
        &["ruined_orbital_ring_planet"],
        false,
    );
    assert_eq!(marks.of("fx_not_defined"), None);
}

/// The base game's orbitals leave only `has_orbital`, its swarm and finished Arc Furnace
/// `has_megastructure`, and the furnace its own flag and model.
#[test]
fn the_installs_types_leave_their_own_marks() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let marks = body_marks(
        gd,
        [
            "habitat_major_orbital",
            "habitat_minor_orbital",
            "dyson_swarm_3",
            "think_tank_3",
            "orbital_arc_furnace_4",
        ],
    );
    for orbital in ["habitat_major_orbital", "habitat_minor_orbital"] {
        assert_leaves(&marks, orbital, &["has_orbital"], false);
    }
    assert_leaves(&marks, "dyson_swarm_3", &["has_megastructure"], false);
    assert_leaves(&marks, "think_tank_3", &["has_megastructure"], false);
    assert_leaves(
        &marks,
        "orbital_arc_furnace_4",
        &["has_megastructure", "has_arc_furnace"],
        true,
    );
}
