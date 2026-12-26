//! The types a megastructure row may become and what each leaves, on a hand-written install:
//! a swarm chain and a sphere chain built over it, and a type linked to neither.

use crate::common;

use sgf_core::message::Message;
use sgf_core::ops::{
    BodyMarks, FlagHolder, MegastructureLeaves, MegastructurePlace, ModifierHost, Op,
};
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::complete::CompleteError;
use sgf_gamedata::construction::body_marks::type_choices;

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
	on_dismantle_complete = {
		fromfrom.planet = { remove_modifier = fx_swarm_2_mod }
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
fx_furnace_1 = {
	on_build_complete = {
		every_system_planet = {
			limit = { is_star = no NOT = { has_deposit = fx_works_1 } }
			add_deposit = fx_works_1
		}
	}
}
fx_furnace_2 = {
	upgrade_from = { fx_furnace_1 }
	on_build_complete = {
		every_system_planet = {
			limit = { is_star = no }
			remove_deposit = fx_works_1
			add_deposit = fx_works_2
		}
	}
}
";

/// Alari's star 0 of the 4.5 sample under row 16 of `kind`, owned by country 0.
fn standing(kind: &str) -> Session {
    standing_with(kind, |_| {})
}

/// [`standing`] with `edit` made too.
fn standing_with(kind: &str, edit: impl FnOnce(&mut String)) -> Session {
    common::open_4_5_edited(|text| {
        edit(text);
        let at = text
            .find("\nmegastructures=\n{\n")
            .expect("a megastructures table");
        let at = at + text[at..].find("\t16777231=none\n").expect("its last slot") + 15;
        text.insert_str(at, &row(16, kind));
    })
}

/// Row `id` of `kind` on the star, owned by country 0.
fn row(id: u32, kind: &str) -> String {
    format!(
        "\t{id}=\n\t{{\n\t\ttype=\"{kind}\"\n\t\tcoordinate=\n\t\t{{\n\t\t\tx=0\n\t\t\ty=0\n\t\t\torigin=169\n\t\t}}\n\t\towner=0\n\t\tplanet=0\n\t\torbitals=\n\t\t{{\n\t\t}}\n\t\tbuild_queue=4294967295\n\t}}\n"
    )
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
    } = GameData::complete(Some(&gd), &session, op).expect("complete")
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
    let filled = GameData::complete(Some(&gd), &session, op).expect("complete");
    let mut session = session;
    let refusal = session.apply(filled).expect_err("refused");
    assert_eq!(
        refusal.to_string(),
        "Can't change Fx swarm 2 #16, because fx_tank isn't a stage of fx_swarm_2's build chain or of one linked to it."
    );
}

/// Stage 2 adds its modifier where stage 1's, the star's only one, goes. Both stages leave the
/// owner's counter at 1.
#[test]
fn a_stage_change_swaps_the_bodys_only_modifier() {
    let (_dir, gd) = install();
    let mut session = standing_with("fx_swarm_1", |text| {
        let insert = |text: &mut String, anchors: &[&str], lines: &str| {
            let mut at = 0;
            for anchor in anchors {
                at += text[at..].find(anchor).expect("an anchor") + anchor.len();
            }
            text.insert_str(at, lines);
        };
        insert(
            text,
            &[
                "\n\t\t0=\n\t\t{\n\t\t\tplanet_class=\"pc_g_star\"\n",
                "\t\t\tbombardment_damage=0\n",
            ],
            "\t\t\ttimed_modifier=\n\t\t\t{\n\t\t\t\titems=\n\t\t\t\t{\n\t\t\t\t\t{\n\t\t\t\t\t\tmodifier=\"fx_swarm_1_mod\"\n\t\t\t\t\t\tdays=-1\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n",
        );
        insert(
            text,
            &[
                "\ncountry=\n{\n\t0=\n\t{\n",
                "\t\tvariables=\n\t\t{\n",
                "\t\t\tastral_threads_scripted_rewards_mult=1\n",
            ],
            "\t\t\tfx_swarm_counter=1\n",
        );
    });
    let op = Op::SetMegastructureType {
        megastructure: 16,
        kind: "fx_swarm_2".to_owned(),
        kinds: Vec::new(),
        marks: Default::default(),
        from: MegastructureLeaves::default(),
        to: MegastructureLeaves::default(),
    };
    let filled = GameData::complete(Some(&gd), &session, op).expect("complete");
    session.apply(filled).expect("the next stage");
    let after = common::written(&session);
    let holds = |line: &str| {
        after
            .lines()
            .any(|l| l.starts_with('+') && l.contains(line))
    };
    assert!(holds("modifier=\"fx_swarm_2_mod\""), "{after}");
    assert!(!holds("modifier=\"fx_swarm_1_mod\""), "{after}");
    assert!(!holds("fx_swarm_counter=0") && !holds("fx_swarm_counter=2"));
}

/// Each stage of the furnace gives every planet of its system a deposit of its own. Planet 5's
/// only one, 23, is the old stage's.
#[test]
fn a_stage_change_swaps_the_planets_deposits() {
    let (_dir, gd) = install();
    for (old, new) in [(1, 2), (2, 1)] {
        let mut session = standing_with(&format!("fx_furnace_{old}"), |text| {
            let at = "\t23=\n\t{\n\t\ttype=";
            let natural = format!("{at}\"d_minerals_2\"");
            assert_eq!(text.matches(&natural).count(), 1);
            *text = text.replace(&natural, &format!("{at}\"fx_works_{old}\""));
        });
        let op = Op::SetMegastructureType {
            megastructure: 16,
            kind: format!("fx_furnace_{new}"),
            kinds: Vec::new(),
            marks: Default::default(),
            from: MegastructureLeaves::default(),
            to: MegastructureLeaves::default(),
        };
        let filled = GameData::complete(Some(&gd), &session, op).expect("complete");
        let Op::SetMegastructureType { from, to, .. } = &filled else {
            panic!("{filled:?}");
        };
        for (leaves, stage) in [(from, old), (to, new)] {
            let deposits = &leaves.construction.deposits;
            let bodies: Vec<u32> = deposits.iter().map(|deposit| deposit.body).collect();
            assert_eq!(bodies, (1..=14).collect::<Vec<u32>>(), "all but the star");
            let kind = format!("fx_works_{stage}");
            assert!(deposits.iter().all(|deposit| deposit.kind == kind));
        }
        session.apply(filled).expect("the other stage");
        let after = common::written(&session);
        let lines = |sign: char, kind: String| {
            let line = |l: &&str| l.starts_with(sign) && l.contains(&kind);
            after.lines().filter(line).count()
        };
        assert_eq!(lines('+', format!("\"fx_works_{new}\"")), 14);
        assert_eq!(lines('-', format!("\"fx_works_{old}\"")), 1, "{after}");
    }
}

fn change(megastructure: u32, kind: &str) -> Op {
    Op::SetMegastructureType {
        megastructure,
        kind: kind.to_owned(),
        kinds: Vec::new(),
        marks: BodyMarks::default(),
        from: MegastructureLeaves::default(),
        to: MegastructureLeaves::default(),
    }
}

fn delete(megastructure: u32) -> Op {
    Op::DeleteMegastructure {
        megastructure,
        dismantle: None,
        marks: BodyMarks::default(),
    }
}

fn move_to(megastructure: u32, body: u32) -> Op {
    Op::MoveMegastructure {
        megastructure,
        at: MegastructurePlace::Body { body },
        marks: BodyMarks::default(),
    }
}

fn batch(ops: &[Op]) -> Op {
    Op::Batch {
        description: Message::text("a batch"),
        ops: ops.to_vec(),
    }
}

/// `ops` in one batch is refused, because they are filled from the save as it stands before the
/// batch: a batch let through shows what it wrote beside what the ops write one at a time.
fn only_one_at_a_time(gd: &GameData, kind: &str, ops: &[Op]) {
    let mut single = standing(kind);
    for op in ops {
        let op = GameData::complete(Some(gd), &single, op.clone()).expect("complete");
        single.apply(op).expect("apply");
    }
    let mut together = standing(kind);
    match GameData::complete(Some(gd), &together, batch(ops)) {
        Err(refusal) => assert_eq!(refusal, CompleteError::OneAtATime),
        Ok(op) => {
            let applied = together.apply(op).map(|_| common::written(&together));
            let (one, batch) = (common::written(&single), applied.expect("apply the batch"));
            let missing = |a: &str, b: &str| -> String {
                a.lines()
                    .filter(|line| line.starts_with('+') && !b.lines().any(|other| other == *line))
                    .map(|line| format!("{line}\n"))
                    .collect()
            };
            panic!(
                "let through; only the batch writes\n{}only one at a time writes\n{}",
                missing(&batch, &one),
                missing(&one, &batch)
            );
        }
    }
}

#[test]
fn a_row_changed_twice_in_a_batch_is_refused() {
    let (_dir, gd) = install();
    let ops = [change(16, "fx_swarm_2"), change(16, "fx_sphere_1")];
    only_one_at_a_time(&gd, "fx_swarm_1", &ops);
}

#[test]
fn a_row_moved_then_changed_in_a_batch_is_refused() {
    let (_dir, gd) = install();
    let ops = [move_to(16, 5), change(16, "fx_swarm_2")];
    only_one_at_a_time(&gd, "fx_swarm_1", &ops);
}

#[test]
fn a_row_changed_then_deleted_in_a_batch_is_refused() {
    let (_dir, gd) = install();
    let ops = [change(16, "fx_swarm_2"), delete(16)];
    only_one_at_a_time(&gd, "fx_swarm_1", &ops);
}

/// Two rows of the star, one of whose types leaves a flag on it, deleted in one batch either way
/// round.
#[test]
fn rows_of_one_body_deleted_in_a_batch_go_as_they_do_alone() {
    let (_dir, gd) = install();
    let open = || {
        let mut session = standing_with("fx_swarm_2", |text| {
            let last = "\t16777231=none\n";
            let at = text.find("\nmegastructures=\n{\n").expect("the table");
            let at = at + text[at..].find(last).expect("its last slot") + last.len();
            text.insert_str(at, &row(17, "fx_furnace_1"));
        });
        let flag = Op::AddFlag {
            holder: FlagHolder::Body { body: 0 },
            name: "has_megastructure".to_owned(),
        };
        session.apply(flag).expect("the swarm's flag");
        session
    };
    for ops in [[delete(16), delete(17)], [delete(17), delete(16)]] {
        common::assert_batch_as_alone(&gd, open, &ops);
    }
}
