//! A pre-FTL country moved to another age and taken out of the galaxy: the diff each writes is
//! snapshotted, the reference check finds nothing new in it, and the inverse and undo write the
//! original bytes back.

use sgf_core::entity::{get_government, get_planet_page};
use sgf_core::ops::{
    ClassChange, EmpireFlag, FlagHolder, Op, PlanetClassRule, PreFtlAgeStart, PreFtlGovernment,
    PreFtlRemains, TombWorld,
};
use sgf_core::projections::galaxy::CountryNode;
use sgf_core::session::Session;
use sgf_core::views::GalaxyView;

use crate::common;
use common::diff::{round_trip_step, snapshot_step};
use common::{current, holds, names, open, open_3_4, open_4_5, open_4_6, references};

/// Of the 4.4 sample: an industrial country and one still in the Stone Age.
const INDUSTRIAL_4_4: u32 = 41;
const STONE_4_4: (u32, u32) = (43, 2061);
/// Of the 4.5 sample: two hive minds, one in the Stone Age, and their homeworlds; and the
/// country on a segment of a shattered ring.
const HIVE_4_5: (u32, u32) = (36, 1383);
const ATOMIC_4_5: (u32, u32) = (37, 1417);
const RING_4_5: (u32, u32) = (42, 2447);
/// Of the 4.6 sample.
const STEAM_4_6: (u32, u32) = (234_881_050, 1170);
/// The player empire in every sample.
const PLAYER: u32 = 0;

const AGES: [&str; 10] = [
    "stone_age",
    "bronze_age",
    "iron_age",
    "late_medieval_age",
    "renaissance_age",
    "steam_age",
    "industrial_age",
    "machine_age",
    "atomic_age",
    "early_space_age",
];

/// The start of an age whose government is `kind` with `civics`, its emblem `icon` in
/// `colors`.
fn start(kind: Option<&str>, civics: &[&str], icon: &str, colors: [&str; 2]) -> PreFtlAgeStart {
    PreFtlAgeStart {
        cleared_flags: names(&AGES),
        flags: names(&["recently_advanced"]),
        government: Some(PreFtlGovernment {
            kind: kind.map(str::to_owned),
            authority: None,
            civics: names(civics),
        }),
        flag: Some(EmpireFlag {
            icon_category: "pre_ftl".to_owned(),
            icon_file: icon.to_owned(),
            background: "new_dawn.dds".to_owned(),
            primary: colors[0].to_owned(),
            secondary: colors[1].to_owned(),
        }),
        deposits: Vec::new(),
    }
}

fn stone() -> PreFtlAgeStart {
    start(
        Some("gov_tribal_society"),
        &["civic_secret_of_fire", "civic_the_wheel"],
        "preftl_stone_age.dds",
        ["turquoise", "green"],
    )
}

fn set(country: u32, age: &str, name: Option<&str>, start: PreFtlAgeStart) -> Op {
    Op::SetPreFtlAge {
        country,
        age: age.to_owned(),
        name: name.map(str::to_owned),
        start,
    }
}

fn remove(country: u32) -> Op {
    Op::DeletePreFtl {
        country,
        leave: PreFtlRemains::Planet,
    }
}

fn nuke(country: u32) -> Op {
    Op::DeletePreFtl {
        country,
        leave: PreFtlRemains::TombWorld(TombWorld {
            class: Some(PlanetClassRule {
                class: "pc_nuked".to_owned(),
                change: ClassChange::Any,
                models: 5,
            }),
            deposits: names(&["d_metal_boneyard"]),
            flags: names(&["nuked_planet_anomalies_disabled"]),
        }),
    }
}

fn country(session: &Session, id: u32) -> Option<CountryNode> {
    let countries = &session.graph().countries;
    countries.iter().find(|c| c.id == id).cloned()
}

fn ages_held(node: &CountryNode) -> Vec<&str> {
    let flags = node.flags.iter().map(|flag| flag.name.as_str());
    flags.filter(|flag| AGES.contains(flag)).collect()
}

/// Apply, undo and redo `op` on `session` with its details built, snapshot what it writes, and
/// check that the reference check finds nothing it did not find before, that the galaxy and the
/// details are the ones a fresh open of the bytes gives, and that the inverse writes the
/// original bytes. Returns the session as edited.
#[track_caller]
fn change(session: Session, name: &str, op: Op, description: &str) -> Session {
    let mut session = common::warm(session);
    let before = references::described(&references::check(&current(&session)));
    let result = snapshot_step(&mut session, name, op);
    assert_eq!(result.entry.description.to_string(), description);
    let after = references::described(&references::check(&current(&session)));
    assert_eq!(after, before, "{name}: what the reference check finds");
    let mut fresh = common::reopened(&mut session.clone());
    assert_eq!(
        GalaxyView::from(session.graph()),
        GalaxyView::from(fresh.graph()),
        "{name}: the galaxy"
    );
    fresh.warm_details().expect("details");
    for id in session.graph().systems.keys() {
        assert_eq!(
            session.details().expect("details").raw(*id),
            fresh.details().expect("details").raw(*id),
            "{name}: system {id}"
        );
    }
    let mut undone = session.clone();
    undone.apply_inverse(result.inverse).expect("the inverse");
    assert!(holds(&undone, undone.doc().original()), "{name}: inverse");
    assert_eq!(undone.doc().meta(), undone.doc().original_meta(), "{name}");
    session
}

#[test]
fn an_earlier_age_brings_its_flag_government_and_emblem() {
    let session = change(
        open(),
        "earlier",
        set(INDUSTRIAL_4_4, "stone_age", Some("Stone Age"), stone()),
        "Set empire #41 to the Stone Age",
    );
    let node = country(&session, INDUSTRIAL_4_4).expect("the country");
    assert_eq!(node.preftl_age.as_deref(), Some("stone_age"));
    assert_eq!(ages_held(&node), ["stone_age"]);
    assert_eq!(node.colors[..2], ["turquoise", "green"]);
    let government = get_government(session.doc(), INDUSTRIAL_4_4);
    let government = government.expect("the country").expect("a government");
    assert_eq!(
        government.civics,
        ["civic_secret_of_fire", "civic_the_wheel"]
    );
}

#[test]
fn a_later_age_in_4_6_reads_back() {
    let start = start(
        Some("gov_fragmented_nation_states"),
        &[
            "civic_increasing_urbanization",
            "civic_atmospheric_pollution",
        ],
        "preftl_industrial_age.dds",
        ["orange", "red_orange"],
    );
    let op = set(STEAM_4_6.0, "industrial_age", Some("Industrial Age"), start);
    let session = change(
        open_4_6(),
        "later",
        op,
        "Set empire #234881050 to the Industrial Age",
    );
    let node = country(&session, STEAM_4_6.0).expect("the country");
    assert_eq!(ages_held(&node), ["industrial_age"]);
}

/// A hive mind's civics leave its government's type, and the age puts two blockers on its
/// homeworld.
#[test]
fn a_hive_minds_age_can_bring_deposits() {
    let mut start = start(
        None,
        &[
            "civic_hive_centralized_consciousness",
            "civic_hive_atmospheric_pollution",
        ],
        "preftl_machine_age.dds",
        ["dark_teal", "indigo"],
    );
    start.deposits = names(&["d_collapsed_burrows", "d_failing_infrastructure"]);
    let kinds = |session: &Session| -> Vec<String> {
        let page = get_planet_page(session.doc(), HIVE_4_5.1).expect("the homeworld");
        page.deposits.into_iter().map(|d| d.kind).collect()
    };
    let before = kinds(&open_4_5());
    let op = set(HIVE_4_5.0, "machine_age", Some("Machine Age"), start);
    let session = change(
        open_4_5(),
        "hive_mind",
        op,
        "Set empire #36 to the Machine Age",
    );
    let added = kinds(&session);
    assert_eq!(added[..before.len()], before);
    assert_eq!(
        added[before.len()..],
        ["d_collapsed_burrows", "d_failing_infrastructure"]
    );
}

/// An age the install does not know has no start: the field, the flag and the situation are
/// written, and the age it leaves loses its flag though nothing listed it.
#[test]
fn an_unknown_age_is_written_alone() {
    let op = set(STONE_4_4.0, "a_mods_own_age", None, Default::default());
    let session = change(
        open(),
        "unknown",
        op,
        "Set empire #43 to the pre-FTL age a_mods_own_age",
    );
    let node = country(&session, STONE_4_4.0).expect("the country");
    assert_eq!(node.preftl_age.as_deref(), Some("a_mods_own_age"));
    let flags: Vec<&str> = node.flags.iter().map(|flag| flag.name.as_str()).collect();
    assert!(flags.contains(&"a_mods_own_age") && !flags.contains(&"stone_age"));
}

/// A country whose field and flag disagree has another age's flag taken off when set to the age
/// its field names, and a country whose only flag is its age keeps a `flags` block.
#[test]
fn a_flag_that_disagrees_with_the_field_is_put_right() {
    let mut session = open();
    let holder = FlagHolder::Country {
        country: STONE_4_4.0,
    };
    let flag = Op::AddFlag {
        holder,
        name: "iron_age".to_owned(),
        value: None,
    };
    session.apply(flag).expect("the flag");
    let op = set(STONE_4_4.0, "stone_age", None, stone());
    round_trip_step(&mut session, "disagreeing", op);
    let node = country(&session, STONE_4_4.0).expect("the country");
    assert_eq!(ages_held(&node), ["stone_age"]);

    let mut session = open();
    let others: Vec<String> = country(&session, STONE_4_4.0)
        .expect("the country")
        .flags
        .into_iter()
        .map(|flag| flag.name)
        .filter(|flag| flag != "stone_age")
        .collect();
    for name in others {
        session
            .apply(Op::RemoveFlag { holder, name })
            .expect("the flag");
    }
    let op = set(STONE_4_4.0, "bronze_age", None, Default::default());
    round_trip_step(&mut session, "only flag", op);
    let node = country(&session, STONE_4_4.0).expect("the country");
    let flags: Vec<&str> = node.flags.iter().map(|flag| flag.name.as_str()).collect();
    assert_eq!(flags, ["bronze_age"]);
}

/// The player's flag stands in the save's `meta` too, and the inverse puts both back.
#[test]
fn a_country_that_is_no_pre_ftl_is_written_what_it_can_take() {
    let mut session = open();
    let op = set(PLAYER, "stone_age", None, stone());
    let result = round_trip_step(&mut session, "the player", op);
    let node = country(&session, PLAYER).expect("the country");
    assert_eq!(node.preftl_age.as_deref(), Some("stone_age"));
    session.apply_inverse(result.inverse).expect("the inverse");
    assert!(holds(&session, session.doc().original()));
    assert_eq!(session.doc().meta(), session.doc().original_meta());
}

#[test]
fn a_removed_civilisation_leaves_its_planet() {
    let session = change(open(), "removed", remove(STONE_4_4.0), "Removed empire #43");
    assert_eq!(country(&session, STONE_4_4.0), None);
    let page = get_planet_page(session.doc(), STONE_4_4.1).expect("the planet");
    assert_eq!((page.colony, page.owner), (None, None));
}

#[test]
fn a_nuked_civilisation_leaves_a_tomb_world() {
    let kinds = |session: &Session| -> Vec<String> {
        let page = get_planet_page(session.doc(), ATOMIC_4_5.1).expect("the planet");
        page.deposits.into_iter().map(|d| d.kind).collect()
    };
    let mut wanted = kinds(&open_4_5());
    wanted.push("d_metal_boneyard".to_owned());
    let session = change(
        open_4_5(),
        "nuked",
        nuke(ATOMIC_4_5.0),
        "Removed empire #37 and left a tomb world",
    );
    assert_eq!(country(&session, ATOMIC_4_5.0), None);
    let page = get_planet_page(session.doc(), ATOMIC_4_5.1).expect("the planet");
    assert_eq!(page.class, "pc_nuked");
    assert!(page.colony.is_none());
    assert_eq!(kinds(&session), wanted);
}

/// Every pre-FTL country of the samples goes and changes age without breaking a reference.
#[test]
fn every_civilisation_of_the_samples_takes_both() {
    for (label, open) in [
        ("4.4", open as fn() -> Session),
        ("4.5", open_4_5),
        ("4.6", open_4_6),
    ] {
        let session = open();
        let found = references::described(&references::check(session.doc().original()));
        let countries: Vec<(u32, String)> = session
            .graph()
            .countries
            .iter()
            .filter_map(|c| Some((c.id, c.preftl_age.clone()?)))
            .collect();
        assert!(!countries.is_empty(), "{label}");
        let mut removed = session.clone();
        let mut aged = session;
        for (id, age) in countries {
            let next = AGES.iter().find(|next| **next != age).expect("another");
            aged.apply(set(id, next, None, stone()))
                .unwrap_or_else(|e| panic!("{label} {id}: {e}"));
            match removed.apply(nuke(id)) {
                Ok(_) => assert_eq!(country(&removed, id), None),
                Err(e) => assert!(e.to_string().contains("ring world"), "{label} {id}: {e}"),
            }
        }
        for (what, session) in [("aged", aged), ("removed", removed)] {
            let now = references::described(&references::check(&current(&session)));
            assert_eq!(now, found, "{label} {what}");
        }
    }
}

#[test]
fn what_would_not_read_back_is_refused() {
    let mut session = open();
    common::assert_refusals(
        &mut session,
        [
            (
                set(999_999, "stone_age", None, stone()),
                "country 999999 does not exist",
            ),
            (
                set(STONE_4_4.0, "stone_age", Some("Stone Age"), stone()),
                "empire #43 is already at Stone Age",
            ),
            (
                set(STONE_4_4.0, "stone age", None, stone()),
                "\"stone age\" cannot be written as a pre-FTL age",
            ),
            (remove(999_999), "country 999999 does not exist"),
            (remove(PLAYER), "country 0 is not a pre-FTL civilisation"),
        ],
    );
    common::assert_refusals(
        &mut open_4_5(),
        [(
            remove(RING_4_5.0),
            "the colony on planet 2447 cannot be removed: removing a colony from a ring world section \
         hasn't been tested in game",
        )],
    );
    let mut old = open_3_4();
    let refusal = old.apply(remove(PLAYER)).expect_err("a 3.4 save");
    assert!(refusal.to_string().contains("4.0"), "{refusal}");
}
