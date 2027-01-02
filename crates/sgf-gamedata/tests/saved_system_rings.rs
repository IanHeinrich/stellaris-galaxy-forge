//! The ring world of a system kept in a file, judged by the install: what its rings set, how the
//! card says it, and what is left out where the install or the system has no ring.

use sgf_core::ops::{BodyName, GivenName, KeptSection, NewModifier, Op, ScriptVariable};
use sgf_core::saved_system::SavedSystem;
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::construction::ring_world::{RingStage, ring_world};
use sgf_gamedata::generate::summary::PlantingKind;
use sgf_gamedata::saved_systems::{MissingKind, add_op, keep, missing, summary};

use crate::common::{self, INSTALL, SAMPLE_4_5_LATE, SAMPLE_4_6_LATE, SPOT, open_4_5};

const TODAY: &str = "2026-12-30";
/// A one-star system of the 4.5 sample with no megastructure.
const PLAIN: u32 = 1;

fn fitted(mut session: Session, gd: &GameData) -> Session {
    GameData::fit(Some(gd), &mut session);
    session
}

fn kept(gd: Option<&GameData>, session: &Session, system: u32) -> SavedSystem {
    keep(gd, session, system, TODAY.to_owned())
        .unwrap_or_else(|e| panic!("system {system}: {e}"))
        .0
}

fn section(class: &str) -> KeptSection {
    KeptSection {
        class: class.to_owned(),
        size: 10,
        orbit: 45.0,
        angle: 30.0,
        name: Some(GivenName::fixed("NAME_Ring_Section")),
        flags: vec!["megastructure".to_owned(), "fx_event".to_owned()],
        ..KeptSection::default()
    }
}

/// How the card names each ring world, and how many planets it counts.
fn on_card(gd: Option<&GameData>, saved: &SavedSystem) -> (Vec<String>, u32) {
    let card = summary(gd, &saved.system);
    let rings = card.comes_with.iter();
    let named = rings
        .filter(|planting| planting.kind != PlantingKind::Anomaly)
        .map(|planting| planting.name.clone());
    (named.collect(), card.planets.max)
}

/// A fallen empire's nine sections with a ruin, and four ruins alone.
#[test]
fn a_ring_world_comes_with_the_system() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = fitted(Session::open(SAMPLE_4_5_LATE).expect("open"), gd);
    for (system, sections, rows) in [(474, 9, 1), (390, 0, 4)] {
        let whole = kept(Some(gd), &session, system);
        let held = |saved: &SavedSystem| {
            let rows = saved.system.megastructures.iter();
            let rows = rows.filter(|row| row.kind.starts_with("ring_world"));
            (saved.system.sections.len(), rows.count())
        };
        assert_eq!(held(&whole), (sections, rows), "{system}");
        assert_eq!(missing(gd, &whole), []);
        let (named, planets) = on_card(Some(gd), &whole);
        assert_eq!(named, ["Ring World"], "{system}");
        assert_eq!(planets, whole.system.planets.len() as u32, "{system}");
        for mut session in [
            session.clone(),
            fitted(Session::open(SAMPLE_4_6_LATE).expect("open"), gd),
        ] {
            let op = add_op(Some(gd), &session, &whole, SPOT, None, &[]).expect("an op");
            let result = session.apply(op).expect("the add");
            let said = result.entry.description.to_string();
            assert!(said.contains("1 ring world"), "{said}");
            let again = kept(Some(gd), &session, result.created.systems[0]);
            assert_eq!(held(&again), (sections, rows), "{system}");
            assert_eq!(again.system.flags, whole.system.flags, "{system}");
        }
    }
}

/// A ring at four stages, as the add dialog writes one, is kept whole and written again.
#[test]
fn a_ring_the_editor_added_is_kept_at_each_stage() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let marks = gd.ring_marks();
    for flag in [
        "ring_world_built",
        "ring_section_1",
        "ring_section_2",
        "ring_section_3",
    ] {
        assert!(
            marks.system_flags.iter().any(|held| held == flag),
            "{flag}: {marks:?}"
        );
    }
    assert!(marks.section_flags.contains(&"megastructure".to_owned()));

    let mut session = fitted(open_4_5(), gd);
    let stages = [
        RingStage::Finished,
        RingStage::Finished,
        RingStage::Frame,
        RingStage::Ruined,
    ];
    let culture = Some("mammalian_01");
    let ring = ring_world(gd, "ring_world_1", &stages, culture, &[]).expect("a ring");
    let flags = ring.system_flags.clone();
    let owner = None;
    let system = PLAIN;
    session
        .apply(Op::AddRingWorld {
            system,
            owner,
            ring,
        })
        .expect("the ring");
    let whole = kept(Some(gd), &session, PLAIN);
    assert_eq!(whole.system.sections.len(), 6);
    let icons = whole
        .system
        .sections
        .iter()
        .filter(|s| s.megastructure_icon);
    assert_eq!(icons.count(), 2, "each habitable section");
    for section in &whole.system.sections {
        assert_eq!(section.flags, ["megastructure"]);
        assert!(section.entity_name.is_some(), "{section:?}");
    }
    let rows = &whole.system.megastructures;
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().any(|row| row.name.is_some()), "{rows:?}");
    for flag in &flags {
        assert!(whole.system.flags.contains(flag), "{flag}");
    }
    let op = add_op(Some(gd), &session, &whole, SPOT, None, &[]).expect("an op");
    let copy = session.apply(op).expect("the add").created.systems[0];
    let mut again = kept(Some(gd), &session, copy).system;
    assert_eq!(again.megastructures, whole.system.megastructures);
    assert_eq!(again.flags, whole.system.flags);
    for (held, written) in whole.system.sections.iter().zip(&mut again.sections) {
        assert!((held.orbit - written.orbit).abs() < 1e-3);
        assert!((held.angle - written.angle).abs() < 1e-3);
        (written.orbit, written.angle) = (held.orbit, held.angle);
        assert_eq!(written, held);
    }
}

/// Gigastructural Engineering counts the sections in a variable and flags the star.
#[test]
fn a_mods_rings_say_what_they_set() {
    let Some(gd) = common::giga() else {
        return;
    };
    let marks = gd.ring_marks();
    let holds = |list: &[String], name: &str| list.iter().any(|held| held == name);
    assert!(holds(&marks.star_flags, "has_megastructure"), "{marks:?}");
    assert!(holds(&marks.system_variables, "ring_segments"), "{marks:?}");
    assert!(holds(&marks.system_flags, "ring_05"), "{marks:?}");
}

/// The class, the deposits and the modifiers of a section are looked up as a planet's are, and the
/// file's say on flags and variables goes for nothing.
#[test]
fn a_ring_world_is_judged_by_the_install() {
    let class = "pc_ringworld_seam = { entity = \"e\" ringworld = yes }\n";
    let (_dir, far) = common::hand_written_with_mods(
        &[("common/planet_classes/none.txt", "")],
        &[("Far Stars", &[("common/planet_classes/far.txt", class)])],
    );
    let session = open_4_5();
    let mut saved = kept(None, &session, PLAIN);
    let mut lost = section("pc_ringworld_seam");
    lost.deposits = vec!["d_not_here".to_owned()];
    lost.modifiers = vec![NewModifier::permanent("m_not_here")];
    saved.system.sections = vec![lost, section("pc_ringworld_gone")];
    saved.system.flags = vec!["ring_world_built".to_owned()];
    saved.system.variables = vec![ScriptVariable {
        name: "ring_segments".to_owned(),
        value: 3.0,
    }];
    let lacks: Vec<(MissingKind, String)> = missing(&far, &saved)
        .into_iter()
        .map(|item| (item.kind, item.key))
        .collect();
    for (kind, key) in [
        (MissingKind::PlanetClass, "pc_ringworld_gone"),
        (MissingKind::Deposit, "d_not_here"),
        (MissingKind::Modifier, "m_not_here"),
    ] {
        assert!(lacks.contains(&(kind, key.to_owned())), "{lacks:?}");
    }
    assert!(!lacks.iter().any(|(_, key)| key == "pc_ringworld_seam"));

    for gd in [Some(&far), None] {
        let mut session = session.clone();
        let (named, _) = on_card(gd, &saved);
        assert_eq!(named, ["Ring World"], "without the game's own words");
        let op = add_op(gd, &session, &saved, SPOT, None, &[]).expect("an op");
        let id = session.apply(op).expect("the add").created.systems[0];
        let again = kept(gd, &session, id);
        assert_eq!(again.system.sections.len(), 2);
        assert_eq!(again.system.sections[0].flags, ["megastructure"]);
        assert_eq!(
            (again.system.flags, again.system.variables.len()),
            (Vec::new(), 0)
        );
        let source = again.mods.get("pc_ringworld_seam").map(String::as_str);
        assert_eq!(source, gd.map(|_| "Far Stars"));
    }
}

/// A section named for its place in the ring is no named planet; one a colony named is.
#[test]
fn a_card_names_the_sections_a_colony_named() {
    let mut saved = kept(None, &open_4_5(), PLAIN);
    let before = summary(None, &saved.system).named_bodies.len();
    let mut named = section("pc_ringworld_habitable");
    named.name = Some(GivenName {
        name: BodyName::Typed("New Rim".to_owned()),
        fixed: false,
    });
    saved.system.sections = vec![section("pc_ringworld_seam"), named];
    let bodies = summary(None, &saved.system).named_bodies;
    assert_eq!(bodies.len(), before + 1);
    assert!(bodies.iter().any(|body| body.name == "New Rim"));
}
