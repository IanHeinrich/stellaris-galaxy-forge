//! A megastructure's type changed in place on the 4.5 sample: a Dyson Swarm on Alari's star
//! made a Dyson Sphere and back, with what each type's build leaves as the install gives it.

use std::collections::BTreeMap;

use sgf_core::entity::views::EntityKind;
use sgf_core::ops::{
    BodyMarks, ConstructionModifier, MegastructureConstruction, MegastructureDismantle,
    MegastructureLeaves, MegastructureMarks, ModifierHost, Op, TimedModifier, VariableStep,
};
use sgf_core::session::Session;

use crate::common;
use common::diff::{round_trip, snapshot_step};
use common::edit::{ALARI, insert_after, megastructure_row, open_4_5_edited, planet_text};
use common::{assert_refusals, entity_text};

const SWARM: u32 = 16;

/// Alari's star 0 under Dyson Swarm 16 of country 0, at its third stage: the star's flag and
/// permanent modifier, and the owner's counter at 1.
fn swarm() -> Session {
    open_4_5_edited(|text| {
        let star = "\n\t\t0=\n\t\t{\n\t\t\tplanet_class=\"pc_g_star\"\n";
        insert_after(
            text,
            &[star, "\t\t\tplanet_orbitals=\n\t\t\t{\n\t\t\t}\n"],
            &format!("\t\t\tmegastructure={SWARM}\n"),
        );
        insert_after(
            text,
            &[star, "\t\t\tbombardment_damage=0\n"],
            "\t\t\ttimed_modifier=\n\t\t\t{\n\t\t\t\titems=\n\t\t\t\t{\n\t\t\t\t\t{\n\t\t\t\t\t\tmodifier=\"dyson_swarm_3_mod\"\n\t\t\t\t\t\tdays=-1\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n",
        );
        insert_after(
            text,
            &[star, "\t\t\tflags=\n\t\t\t{\n"],
            "\t\t\t\thas_megastructure=62808000\n",
        );
        insert_after(
            text,
            &[
                "\ncountry=\n{\n\t0=\n\t{\n",
                "\t\tvariables=\n\t\t{\n",
                "\t\t\tastral_threads_scripted_rewards_mult=1\n",
            ],
            "\t\t\tdyson_swarm_counter=1\n",
        );
        megastructure_row(
            text,
            SWARM,
            "dyson_swarm_3",
            ALARI,
            "\t\towner=0\n\t\tplanet=0\n",
        );
    })
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Every stage of the swarm's chain and of the sphere's, which `upgrade_from` links to it.
fn chains() -> Vec<String> {
    let mut kinds = names(&["dyson_swarm_1", "dyson_swarm_2", "dyson_swarm_3"]);
    kinds.extend((0..=5).map(|stage| format!("dyson_sphere_{stage}")));
    kinds
}

fn marks() -> BodyMarks {
    let mega = MegastructureMarks {
        flags: names(&["has_megastructure"]),
        system_flags: names(&["conduit_excluded"]),
        country_flags: names(&["built_dyson_sphere_swarm"]),
        modifiers: names(&["dyson_swarm_3_mod"]),
        ..MegastructureMarks::default()
    };
    BodyMarks(BTreeMap::from([
        ("dyson_swarm_3".to_owned(), mega.clone()),
        ("dyson_sphere_2".to_owned(), MegastructureMarks::default()),
    ]))
}

/// What a third-stage swarm's build leaves on Alari.
fn swarm_leaves() -> MegastructureLeaves {
    MegastructureLeaves {
        body_flags: names(&["has_megastructure"]),
        system_flags: names(&["conduit_excluded"]),
        country_flags: Vec::new(),
        construction: MegastructureConstruction {
            modifiers: vec![ConstructionModifier {
                on: ModifierHost::Body { body: 0 },
                timed: TimedModifier {
                    modifier: "dyson_swarm_3_mod".to_owned(),
                    days: None,
                },
            }],
            deposits: Vec::new(),
            variables: vec![VariableStep {
                variable: "dyson_swarm_counter".to_owned(),
                by: 1,
            }],
        },
    }
}

/// What a second-stage sphere's build leaves on Alari.
fn sphere_leaves() -> MegastructureLeaves {
    MegastructureLeaves {
        system_flags: names(&["dyson_sphere_built"]),
        country_flags: names(&["built_dyson_sphere", "built_dyson_sphere_swarm"]),
        ..MegastructureLeaves::default()
    }
}

fn to_sphere() -> Op {
    Op::SetMegastructureType {
        megastructure: SWARM,
        kind: "dyson_sphere_2".to_owned(),
        kinds: chains(),
        marks: marks(),
        from: swarm_leaves(),
        to: sphere_leaves(),
    }
}

/// [`swarm`] with a second third-stage swarm of country 0 on the same star, the system's
/// conduit flag and the owner's swarm flag, which each swarm leaves.
fn two_swarms() -> Session {
    open_4_5_edited(|text| {
        let star = "\n\t\t0=\n\t\t{\n\t\t\tplanet_class=\"pc_g_star\"\n";
        insert_after(
            text,
            &[star, "\t\t\tplanet_orbitals=\n\t\t\t{\n\t\t\t}\n"],
            &format!("\t\t\tmegastructure={SWARM}\n"),
        );
        insert_after(
            text,
            &[star, "\t\t\tbombardment_damage=0\n"],
            "\t\t\ttimed_modifier=\n\t\t\t{\n\t\t\t\titems=\n\t\t\t\t{\n\t\t\t\t\t{\n\t\t\t\t\t\tmodifier=\"dyson_swarm_3_mod\"\n\t\t\t\t\t\tdays=-1\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n",
        );
        insert_after(
            text,
            &[star, "\t\t\tflags=\n\t\t\t{\n"],
            "\t\t\t\thas_megastructure=62808000\n",
        );
        insert_after(
            text,
            &[
                "\ngalactic_object=\n{\n",
                "\n\t169=\n\t{\n",
                "\t\tflags=\n\t\t{\n",
            ],
            "\t\t\tconduit_excluded=62808000\n",
        );
        insert_after(
            text,
            &["\ncountry=\n{\n\t0=\n\t{\n", "\t\tflags=\n\t\t{\n"],
            "\t\t\tbuilt_dyson_sphere_swarm=62808000\n",
        );
        let tie = "\t\towner=0\n\t\tplanet=0\n";
        megastructure_row(text, SWARM, "dyson_swarm_3", ALARI, tie);
        megastructure_row(text, SWARM + 1, "dyson_swarm_3", ALARI, tie);
    })
}

/// A swarm made a sphere beside another swarm leaves what the other swarm leaves: the star's
/// flag and modifier, the system's flag and the owner's flag.
#[test]
fn a_change_keeps_what_another_row_leaves() {
    let mut session = two_swarms();
    let to = MegastructureLeaves {
        country_flags: Vec::new(),
        ..sphere_leaves()
    };
    let from = MegastructureLeaves {
        country_flags: names(&["built_dyson_sphere_swarm"]),
        ..swarm_leaves()
    };
    let result = session
        .apply(Op::SetMegastructureType {
            megastructure: SWARM,
            kind: "dyson_sphere_2".to_owned(),
            kinds: chains(),
            marks: marks(),
            from,
            to,
        })
        .expect("apply");
    let star = planet_text(&session, 0);
    assert!(star.contains("dyson_swarm_3_mod"), "{star}");
    assert!(star.contains("has_megastructure"), "{star}");
    let system = entity_text(&session, EntityKind::System, ALARI);
    assert!(system.contains("conduit_excluded"), "{system}");
    assert!(country_text(&session).contains("built_dyson_sphere_swarm"));
    let Op::SetMegastructureType { to: took, .. } = &result.inverse else {
        panic!("{:?}", result.inverse);
    };
    assert!(took.body_flags.is_empty() && took.system_flags.is_empty());
    assert!(took.country_flags.is_empty() && took.construction.modifiers.is_empty());
}

fn country_text(session: &Session) -> String {
    entity_text(session, EntityKind::Country, 0)
}

#[test]
fn swarm_becomes_a_sphere_keeping_its_row() {
    let mut session = swarm();
    let result = snapshot_step(&mut session, "swarm_to_sphere", to_sphere());
    let row = entity_text(&session, EntityKind::Megastructure, SWARM);
    assert!(row.contains("type=\"dyson_sphere_2\""), "{row}");
    assert!(row.contains("owner=0") && row.contains("planet=0"), "{row}");
    let star = planet_text(&session, 0);
    assert!(!star.contains("dyson_swarm_3_mod"), "{star}");
    assert!(!star.contains("has_megastructure"), "{star}");
    assert!(star.contains(&format!("megastructure={SWARM}")), "{star}");
    let country = country_text(&session);
    assert!(country.contains("dyson_swarm_counter=0"), "{country}");
    assert!(country.contains("built_dyson_sphere_swarm="), "{country}");

    let Op::SetMegastructureType { kind, from, to, .. } = &result.inverse else {
        panic!("{:?}", result.inverse);
    };
    assert_eq!(kind, "dyson_swarm_3");
    assert_eq!(from.system_flags, names(&["dyson_sphere_built"]));
    assert_eq!(to.body_flags, names(&["has_megastructure"]));
    assert!(to.system_flags.is_empty(), "the system had no conduit flag");

    // The inverse, sent as an op, gives the swarm back what the change took.
    snapshot_step(&mut session, "sphere_back_to_swarm", result.inverse);
    let star = planet_text(&session, 0);
    assert!(star.contains("dyson_swarm_3_mod"), "{star}");
    assert!(star.contains("has_megastructure"), "{star}");
    let country = country_text(&session);
    assert!(country.contains("dyson_swarm_counter=1"), "{country}");
    assert!(!country.contains("built_dyson_sphere"), "{country}");
}

/// After Vinh (174) goes from country 11 to 16777220, the marks of a type on a row there go to
/// the receiver, and a dismantle takes them back from it.
#[test]
fn a_row_in_a_system_handed_over_marks_the_receiver() {
    let mut session = open_4_5_edited(|text| {
        megastructure_row(
            text,
            SWARM,
            "dyson_swarm_3",
            174,
            "\t\towner=11\n\t\tplanet=511\n",
        );
    });
    let receiver = 16_777_220;
    let country = |session: &Session, id| entity_text(session, EntityKind::Country, id);
    session
        .apply(Op::SetSystemOwner {
            system: 174,
            country: Some(receiver),
        })
        .expect("hand over");
    let loser = country(&session, 11);
    let raised = vec![VariableStep {
        variable: "dyson_sphere_counter".to_owned(),
        by: 1,
    }];
    let mut to = sphere_leaves();
    to.construction.variables = raised.clone();
    session
        .apply(Op::SetMegastructureType {
            megastructure: SWARM,
            kind: "dyson_sphere_2".to_owned(),
            kinds: chains(),
            marks: marks(),
            from: MegastructureLeaves::default(),
            to,
        })
        .expect("a sphere");
    let text = country(&session, receiver);
    assert!(text.contains("\t\t\tbuilt_dyson_sphere="), "{text}");
    assert!(text.contains("\t\t\tdyson_sphere_counter=1\n"), "{text}");
    assert_eq!(country(&session, 11), loser);

    session
        .apply(Op::DeleteMegastructure {
            megastructure: SWARM,
            dismantle: Some(MegastructureDismantle {
                modifiers: Vec::new(),
                deposits: Vec::new(),
                variables: raised,
            }),
            marks: marks(),
        })
        .expect("a deletion");
    let text = country(&session, receiver);
    assert!(text.contains("\t\t\tdyson_sphere_counter=0\n"), "{text}");
}

#[test]
fn change_round_trips() {
    round_trip(swarm(), to_sphere());
}

#[test]
fn change_drops_an_upgrade_under_way() {
    let mut session = open_4_5_edited(|text| {
        megastructure_row(
            text,
            SWARM,
            "dyson_swarm_3",
            ALARI,
            "\t\towner=0\n\t\tplanet=0\n\t\tupgrade=\n\t\t{\n\t\t\tupgrade_to=\"dyson_sphere_2\"\n\t\t\tprogress=0.5\n\t\t}\n",
        );
    });
    session.apply(to_sphere()).expect("apply");
    let row = entity_text(&session, EntityKind::Megastructure, SWARM);
    assert!(!row.contains("upgrade"), "{row}");
}

#[test]
fn refusals() {
    let mut session = swarm();
    let to = |kind: &str, kinds: Vec<String>| Op::SetMegastructureType {
        megastructure: SWARM,
        kind: kind.to_owned(),
        kinds,
        marks: marks(),
        from: swarm_leaves(),
        to: sphere_leaves(),
    };
    assert_refusals(
        &mut session,
        [
            (
                to("dyson_swarm_3", chains()),
                "megastructure 16 is already dyson_swarm_3",
            ),
            (
                to("think_tank_3", chains()),
                "megastructure 16 cannot be changed: think_tank_3 isn't a stage of dyson_swarm_3's build chain or of one linked to it",
            ),
            (
                to("dyson_sphere_2", names(&["dyson_sphere_2"])),
                "megastructure 16 cannot be changed: the game data doesn't define dyson_swarm_3, so Galaxy Forge can't tell which types it can become",
            ),
            (
                to("dyson_sphere_2", Vec::new()),
                "megastructure 16 cannot be changed: without the game data Galaxy Forge can't tell which types it can become",
            ),
            (
                Op::SetMegastructureType {
                    megastructure: 999,
                    kind: "dyson_sphere_2".to_owned(),
                    kinds: chains(),
                    marks: BodyMarks::default(),
                    from: MegastructureLeaves::default(),
                    to: MegastructureLeaves::default(),
                },
                "megastructure 999 does not exist",
            ),
        ],
    );
}
