//! The types a megastructure row may become and what each leaves, on a hand-written install:
//! a swarm chain and a sphere chain built over it, and a type linked to neither.

use crate::common;

use sgf_core::ops::{MegastructureLeaves, ModifierHost, Op};
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::construction::body_marks::{type_choices, with_body_marks};

const INSTALL: &str = "fx_swarm_1 = {
	on_build_start = {
		from = { change_variable = { which = fx_swarm_counter value = 1 } }
	}
	on_build_complete = {
		set_star_flag = fx_conduit_excluded
		fromfrom.planet = {
			add_modifier = { modifier = fx_swarm_1_mod days = -1 }
			set_planet_flag = has_megastructure
		}
	}
}
fx_swarm_2 = {
	upgrade_from = { fx_swarm_1 }
	on_build_complete = {
		fromfrom.planet = {
			remove_modifier = fx_swarm_1_mod
			add_modifier = { modifier = fx_swarm_2_mod days = -1 }
		}
	}
}
fx_sphere_0 = {
	on_build_complete = {
		set_star_flag = fx_sphere_built
		from = { set_country_flag = fx_built_sphere }
	}
}
fx_sphere_1 = {
	upgrade_from = { fx_sphere_0 fx_swarm_2 }
}
fx_tank = {
}
";

/// Alari's star 0 of the 4.5 sample under row 16 of `kind`, owned by country 0.
fn standing(kind: &str) -> Session {
    common::open_4_5_edited(|text| {
        let at = text
            .find("\nmegastructures=\n{\n")
            .expect("a megastructures table");
        let at = at + text[at..].find("\t16777231=none\n").expect("its last slot") + 15;
        text.insert_str(
            at,
            &format!(
                "\t16=\n\t{{\n\t\ttype=\"{kind}\"\n\t\tcoordinate=\n\t\t{{\n\t\t\tx=0\n\t\t\ty=0\n\t\t\torigin=169\n\t\t}}\n\t\towner=0\n\t\tplanet=0\n\t\torbitals=\n\t\t{{\n\t\t}}\n\t\tbuild_queue=4294967295\n\t}}\n"
            ),
        );
    })
}

fn install() -> (tempfile::TempDir, GameData) {
    common::hand_written(&[("common/megastructures/fx.txt", INSTALL)])
}

#[test]
fn a_row_may_become_any_stage_of_the_chains_linked_to_its_own() {
    let (_dir, gd) = install();
    let session = standing("fx_swarm_2");
    let mut choices = type_choices(&gd, &session, 16);
    choices.sort();
    assert_eq!(
        choices,
        ["fx_sphere_0", "fx_sphere_1", "fx_swarm_1", "fx_swarm_2"]
    );
    assert!(type_choices(&gd, &session, 999).is_empty());
}

#[test]
fn a_type_change_takes_what_each_type_leaves() {
    let (_dir, gd) = install();
    let session = standing("fx_swarm_2");
    let op = Op::SetMegastructureType {
        megastructure: 16,
        kind: "fx_sphere_1".to_owned(),
        kinds: Vec::new(),
        marks: Default::default(),
        from: MegastructureLeaves::default(),
        to: MegastructureLeaves::default(),
    };
    let Op::SetMegastructureType {
        kinds,
        marks,
        from,
        to,
        ..
    } = with_body_marks(Some(&gd), &session, op)
    else {
        panic!("not a type change");
    };
    assert!(kinds.contains(&"fx_sphere_1".to_owned()), "{kinds:?}");
    let swarm = marks.of("fx_swarm_2").expect("the swarm's marks");
    assert_eq!(swarm.system_flags, ["fx_conduit_excluded"]);
    assert_eq!(swarm.modifiers, ["fx_swarm_2_mod"]);
    let sphere = marks.of("fx_sphere_1").expect("the sphere's marks");
    assert_eq!(sphere.country_flags, ["fx_built_sphere"]);

    assert_eq!(from.body_flags, ["has_megastructure"]);
    assert_eq!(from.system_flags, ["fx_conduit_excluded"]);
    assert!(from.country_flags.is_empty());
    let modifiers: Vec<(ModifierHost, &str)> = from
        .construction
        .modifiers
        .iter()
        .map(|item| (item.on, item.timed.modifier.as_str()))
        .collect();
    assert_eq!(
        modifiers,
        [(ModifierHost::Body { body: 0 }, "fx_swarm_2_mod")]
    );
    let counters: Vec<(&str, u32)> = from
        .construction
        .variables
        .iter()
        .map(|step| (step.variable.as_str(), step.by))
        .collect();
    assert_eq!(counters, [("fx_swarm_counter", 1)]);

    assert_eq!(
        to.body_flags,
        marks.of("fx_sphere_1").expect("its marks").flags
    );
    assert_eq!(to.system_flags, ["fx_sphere_built"]);
    assert_eq!(to.country_flags, ["fx_built_sphere"]);
    assert!(to.construction.is_empty(), "{:?}", to.construction);

    let mut session = session;
    session
        .apply(Op::SetMegastructureType {
            megastructure: 16,
            kind: "fx_sphere_1".to_owned(),
            kinds,
            marks,
            from,
            to,
        })
        .expect("apply");
}

#[test]
fn a_type_outside_the_linked_chains_gets_only_the_choices() {
    let (_dir, gd) = install();
    let session = standing("fx_swarm_2");
    let op = Op::SetMegastructureType {
        megastructure: 16,
        kind: "fx_tank".to_owned(),
        kinds: Vec::new(),
        marks: Default::default(),
        from: MegastructureLeaves::default(),
        to: MegastructureLeaves::default(),
    };
    let filled = with_body_marks(Some(&gd), &session, op);
    let mut session = session;
    let refusal = session.apply(filled).expect_err("refused");
    assert_eq!(
        refusal.to_string(),
        "megastructure 16 cannot be changed: fx_tank isn't a stage of fx_swarm_2's build chain or of one linked to it"
    );
}
