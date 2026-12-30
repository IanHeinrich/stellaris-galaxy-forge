//! Systems kept in a file with what the install knows of them, and added back.

use std::collections::BTreeSet;

use sgf_core::ops::{
    BodyKind, BodyName, BodySpec, GivenName, NewMegastructure, NewMegastructurePlace, NewModifier,
    Op, PrimaryName, SpecBody, SpecHabitat, SpecMegastructure, SpecMegastructurePlace, SpecStar,
    SystemSpec, TimedModifier,
};
use sgf_core::projections::name::{NameTemplate, NameVariable};
use sgf_core::saved_system::{KeptSystem, SavedSystem};
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::generate::multi_star::file_star_class;
use sgf_gamedata::generate::summary::{Feature, PlantingKind, Presence, Span};
use sgf_gamedata::saved_systems::{
    MissingContent, MissingKind, add_op, keep, missing, name_text, summary,
};

use crate::common::{self, INSTALL, SAMPLE_4_5_LATE, SAMPLE_4_6_LATE, SPOT, open_4_5, open_4_6};

const TODAY: &str = "2026-12-26";

/// The first format's sample file, a binary of the base game but for its made-up mod.
fn sample() -> SavedSystem {
    let json = include_bytes!("../../../testdata/saved-system-1.json");
    SavedSystem::from_json(json).expect("the sample file")
}

fn fitted(path: &str, gd: &GameData) -> Session {
    let mut session = Session::open(path).expect("open the sample");
    GameData::fit(Some(gd), &mut session);
    session
}

fn kept(gd: Option<&GameData>, session: &Session, system: u32) -> SavedSystem {
    keep(gd, session, system, TODAY.to_owned())
        .unwrap_or_else(|e| panic!("system {system}: {e}"))
        .0
}

/// The spec `saved` is added to the 4.6 sample with.
fn added(gd: Option<&GameData>, saved: &SavedSystem, name: Option<&str>) -> SystemSpec {
    let op = add_op(gd, &open_4_6(), saved, SPOT, name.map(str::to_owned), &[]).expect("an op");
    match op {
        Op::AddSystemFromSpec { spec } => spec,
        op => panic!("a lone add, not {}", op.name()),
    }
}

fn modifiers(body: &BodySpec) -> Vec<&str> {
    let timed = body.modifiers.iter().filter(|m| !m.days.is_empty());
    timed.map(|m| m.modifier.as_str()).collect()
}

fn kinds(saved: &SavedSystem) -> Vec<&str> {
    let rows = saved.system.megastructures.iter();
    rows.map(|row| row.kind.as_str()).collect()
}

fn megastructure(kind: &str, body: SpecBody) -> SpecMegastructure {
    SpecMegastructure {
        kind: kind.to_owned(),
        name: None,
        at: SpecMegastructurePlace::Body {
            body,
            body_flags: Vec::new(),
            star_only: false,
        },
        culture: None,
        bypass: None,
        system_modifiers: Vec::new(),
    }
}

/// The add dialog's own types come with what they left, and a file kept without an install has
/// neither the megastructures nor their marks taken off.
#[test]
fn a_megastructure_is_kept_with_what_it_left() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let mut session = fitted(SAMPLE_4_5_LATE, gd);
    // A Dyson Swarm, a Grand Archive and a relay.
    let bare = kept(None, &session, 0);
    assert_eq!(kinds(&bare), [""; 0]);
    assert!(modifiers(&bare.system.star).contains(&"dyson_swarm_3_mod"));
    let whole = kept(Some(gd), &session, 0);
    assert!(modifiers(&whole.system.star).contains(&"dyson_swarm_3_mod"));
    let mut held = kinds(&whole);
    held.sort_unstable();
    assert_eq!(held, ["dyson_swarm_3", "grand_archive_0", "hyper_relay"]);
    assert_eq!(missing(gd, &whole), []);
    for gd in [None, Some(gd)] {
        let card = summary(gd, &whole.system);
        assert_eq!(card.comes_with.len(), 3, "{:?}", card.comes_with);
        assert_eq!(summary(gd, &bare.system).comes_with, []);
    }

    let mut marked = 0;
    for &id in &session.graph().order {
        let saved = kept(Some(gd), &session, id);
        let json = saved.to_json();
        let marks = json.contains("invisible_turret_entity") || json.contains("d_arc_furnace_");
        let furnace = kinds(&saved)
            .iter()
            .any(|kind| kind.starts_with("orbital_arc_furnace"));
        assert_eq!(marks, furnace, "system {id}");
        marked += usize::from(marks);
        assert_eq!(missing(gd, &saved), [], "system {id}");
    }
    assert!(marked > 0);

    let before = common::written(&session);
    let op = add_op(Some(gd), &session, &whole, SPOT, None, &[]).expect("an op");
    let id = session.apply(op).expect("the add").created.systems[0];
    let again = kept(Some(gd), &session, id).system;
    let row = |system: &KeptSystem| -> Vec<SpecMegastructure> {
        let mut rows = system.megastructures.clone();
        rows.sort_by(|a, b| a.kind.cmp(&b.kind));
        rows
    };
    assert_eq!(row(&again), row(&whole.system));
    assert_eq!(modifiers(&again.star), modifiers(&whole.system.star));
    session.undo().expect("undo");
    assert_eq!(common::written(&session), before);
}

fn habitat(host: SpecBody) -> SpecHabitat {
    SpecHabitat {
        host,
        class: "pc_habitat".to_owned(),
        size: 6,
        orbit: 9.899,
        angle: 315.0,
        entity_name: None,
        flags: Vec::new(),
        deposits: vec!["d_not_here".to_owned()],
        modifiers: vec![NewModifier::permanent("m_not_here")],
        name: None,
    }
}

/// A habitat with eight orbitals round it, kept and added to the save and to one of 4.6.
#[test]
fn a_habitat_and_its_orbitals_come_with_the_system() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = fitted(SAMPLE_4_5_LATE, gd);
    let whole = kept(Some(gd), &session, 43);
    let orbitals = |saved: &SavedSystem| {
        let kinds = kinds(saved).into_iter();
        kinds.filter(|kind| kind.ends_with("_orbital")).count()
    };
    assert_eq!((whole.system.habitats.len(), orbitals(&whole)), (1, 8));
    assert_eq!(whole.mods, [].into());
    assert_eq!(missing(gd, &whole), []);
    let card = summary(Some(gd), &whole.system);
    let habitat = &card.comes_with[0];
    assert_eq!(habitat.kind, PlantingKind::Habitat);
    assert_eq!(habitat.name, "Orbital Habitat");
    let rows = (card.comes_with.iter()).filter(|planting| planting.key.ends_with("_orbital"));
    assert_eq!(rows.count(), 2, "each type once");
    for mut session in [session, fitted(SAMPLE_4_6_LATE, gd)] {
        let op = add_op(Some(gd), &session, &whole, SPOT, None, &[]).expect("an op");
        let id = session.apply(op).expect("the add").created.systems[0];
        let again = kept(Some(gd), &session, id);
        assert_eq!((again.system.habitats.len(), orbitals(&again)), (1, 8));
        let [habitat, held] = [&again, &whole].map(|saved| &saved.system.habitats[0]);
        assert_eq!(habitat.name, held.name);
        assert_eq!(habitat.flags, held.flags);
    }
}

/// The class of a habitat, its deposits and its modifiers are looked up as a planet's are, and one round a planet
/// of a companion that is no star on the install is left out, as the game takes none there.
#[test]
fn a_habitat_is_judged_by_the_install() {
    let class = "pc_habitat = { entity = \"e\" }\npc_lamp = { star = yes }\n";
    let (_dir, far) = common::hand_written_with_mods(
        &[("common/planet_classes/none.txt", "")],
        &[("Far Stars", &[("common/planet_classes/far.txt", class)])],
    );
    let mut saved = sample();
    let planet = SpecBody::Planet { index: 0 };
    saved.system.habitats = vec![habitat(planet)];
    let (_bare_dir, bare) = common::hand_written(&[("common/planet_classes/none.txt", "")]);
    let lacks = |gd: &GameData, key: &str| missing(gd, &saved).iter().any(|item| item.key == key);
    assert!(lacks(&bare, "pc_habitat"));
    assert!(!lacks(&far, "pc_habitat"));
    assert!(lacks(&far, "d_not_here"));
    assert!(lacks(&far, "m_not_here"));

    let mut session = open_4_5();
    let op = add_op(Some(&far), &session, &saved, SPOT, None, &[]).expect("an op");
    let id = session.apply(op).expect("the add").created.systems[0];
    let again = kept(Some(&far), &session, id);
    assert_eq!(again.mods["pc_habitat"], "Far Stars");
    session.undo().expect("undo");

    let moon = saved.system.planets[2].moons[0].clone();
    saved.system.planets[1].kind = BodyKind::Star;
    saved.system.planets[1].star_letter = None;
    saved.system.planets[1].moons = vec![moon];
    let satellite = SpecBody::Satellite {
        star: SpecStar::Companion(1),
        index: 0,
    };
    saved.system.habitats = vec![habitat(planet), habitat(satellite)];
    for (class, comes) in [("pc_m_star", 2), ("pc_not_here", 1)] {
        saved.system.planets[1].class = class.to_owned();
        let op = add_op(None, &session, &saved, SPOT, None, &[]).expect("an op");
        let id = session.apply(op).expect("the add").created.systems[0];
        assert_eq!(kept(None, &session, id).system.habitats.len(), comes);
        session.undo().expect("undo");
    }
}

const MARKS: &str = "fx_kept = {
	build_type = orbital
	on_build_complete = {
		set_star_flag = fx_kept_built
		fromfrom.planet = {
			set_planet_flag = has_megastructure
			add_modifier = { modifier = fx_shared days = -1 }
		}
	}
}
fx_named = {
	build_type = orbital
	on_build_complete = {
		set_star_flag = fx_named_built
		fromfrom.planet = {
			set_planet_flag = has_megastructure
			add_modifier = { modifier = fx_shared days = -1 }
			add_modifier = { modifier = fx_own days = -1 }
			set_planet_entity = { entity = invisible_turret_entity }
		}
	}
}
";

/// What a type leaves goes with it, unless another that stays leaves it too, both when a system is
/// kept without a named row and when a file is added on an install that lacks a type.
#[test]
fn a_megastructure_left_out_takes_its_own_marks_with_it() {
    let (_dir, gd) = common::hand_written(&[("common/megastructures/fx.txt", MARKS)]);
    let mut session = open_4_5();
    let mut saved = sample();
    let system = &mut saved.system;
    system.planets[0].modifiers = ["fx_shared", "fx_own"].map(NewModifier::permanent).to_vec();
    system.planets[0].entity_name = Some("invisible_turret_entity".to_owned());
    let flags = ["fx_kept_built", "fx_named_built", "fx_event"];
    system.flags = flags.map(str::to_owned).to_vec();
    let planet = SpecBody::Planet { index: 0 };
    let mut row = megastructure("fx_kept", planet);
    row.system_modifiers = vec![TimedModifier {
        modifier: "fx_foreign".to_owned(),
        days: None,
    }];
    if let SpecMegastructurePlace::Body { body_flags, .. } = &mut row.at {
        *body_flags = ["has_megastructure", "has_orbital"]
            .map(str::to_owned)
            .to_vec();
    }
    system.megastructures = vec![row, megastructure("fx_gone", planet)];
    let lacks: Vec<_> = missing(&gd, &saved)
        .into_iter()
        .filter(|item| item.kind == MissingKind::Megastructure)
        .map(|item| item.key)
        .collect();
    assert_eq!(lacks, ["fx_gone"]);
    assert_eq!(summary(Some(&gd), &saved.system).comes_with.len(), 1);
    assert_eq!(summary(None, &saved.system).comes_with.len(), 2);

    let before = common::written(&session);
    let op = add_op(Some(&gd), &session, &saved, SPOT, None, &[]).expect("an op");
    let id = session.apply(op).expect("the add").created.systems[0];
    let added = kept(Some(&gd), &session, id);
    assert_eq!(kinds(&added), ["fx_kept"]);
    let row = &added.system.megastructures[0];
    assert_eq!(row.at.body_flags(), ["has_megastructure"]);
    assert_eq!(row.system_modifiers, []);
    assert_eq!(added.system.flags, ["fx_kept_built"]);
    assert_eq!(added.system.planets[0].entity_name, None);
    session.undo().expect("undo");
    assert_eq!(common::written(&session), before);

    // Without an install both are written, for the game to judge.
    let op = add_op(None, &session, &saved, SPOT, None, &[]).expect("an op");
    let id = session.apply(op).expect("the add").created.systems[0];
    let details = session.details().expect("details");
    let rows = &details.raw(id).expect("the system").megastructures;
    assert_eq!(rows.len(), 2);
    let body = rows[0].planet.expect("its planet");
    drop(details);
    let mut elsewhere = NameTemplate::plain("fx_format");
    elsewhere.variables.push(NameVariable {
        name: "fx_of".to_owned(),
        value: NameTemplate::plain("fx_elsewhere"),
    });
    let spec = NewMegastructure {
        kind: "fx_named".to_owned(),
        at: NewMegastructurePlace::Body {
            body,
            body_flags: Vec::new(),
            star_only: false,
        },
        name: Some(elsewhere),
        ..NewMegastructure::default()
    };
    session
        .apply(Op::AddMegastructure { system: id, spec })
        .expect("a named row");
    let kept = kept(Some(&gd), &session, id);
    assert_eq!(kinds(&kept), ["fx_kept"]);
    assert_eq!(modifiers(&kept.system.planets[0]), ["fx_shared"]);
    assert_eq!(kept.system.planets[0].entity_name, None);
}

#[test]
fn the_file_says_when_and_by_what_it_was_kept() {
    let session = open_4_5();
    let saved = kept(None, &session, 0);
    assert_eq!(saved.saved, TODAY);
    assert_eq!(saved.app, sgf_core::VERSION);
    assert!(saved.game.contains("v4.5"), "{}", saved.game);
    assert!(saved.mods.is_empty());
}

#[test]
fn the_file_names_the_mods_of_what_the_system_uses_alone() {
    let class = "pc_modded = { entity = \"e\" }\npc_unused = { entity = \"e\" }\n";
    let star = "sc_modded = { class = f_star planet = { key = pc_f_star } }\n";
    let layout = "modded_init = { class = sc_modded planet = { class = star } }\n";
    let (_dir, gd) = common::hand_written_with_mods(
        &[("common/solar_system_initializers/none.txt", "")],
        &[(
            "Far Stars",
            &[
                ("common/planet_classes/far.txt", class),
                ("common/star_classes/far.txt", star),
                ("common/solar_system_initializers/far.txt", layout),
            ],
        )],
    );
    let mut session = open_4_5();
    let mut saved = sample();
    saved.system.star_class = "sc_modded".to_owned();
    saved.system.initializer = "modded_init".to_owned();
    saved.system.planets[0].class = "pc_modded".to_owned();
    let op = add_op(Some(&gd), &session, &saved, SPOT, None, &[]).expect("an op");
    let id = session.apply(op).expect("the add").created.systems[0];
    let named: Vec<(String, String)> = kept(Some(&gd), &session, id).mods.into_iter().collect();
    let far = |key: &str| (key.to_owned(), "Far Stars".to_owned());
    assert_eq!(
        named,
        [far("modded_init"), far("pc_modded"), far("sc_modded")]
    );
}

/// Every class, deposit, modifier and feature of a vanilla save is one the install defines, which
/// shows that each is looked up where the game defines it.
#[test]
fn the_install_defines_all_that_a_vanilla_save_holds() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = fitted(SAMPLE_4_6_LATE, gd);
    let mut unknown: Vec<MissingContent> = Vec::new();
    let mut timed = BTreeSet::new();
    let mut features = BTreeSet::new();
    for &id in &session.graph().order {
        // Without the install, so the marks of its megastructures are looked up too.
        let saved = kept(None, &session, id);
        for item in missing(gd, &saved) {
            if !unknown.contains(&item) {
                unknown.push(item);
            }
        }
        let mut bodies = vec![&saved.system.star];
        bodies.extend(&saved.system.planets);
        while let Some(body) = bodies.pop() {
            timed.extend(modifiers(body).into_iter().map(str::to_owned));
            features.extend(body.modifiers.iter().filter_map(|m| m.feature.clone()));
            bodies.extend(&body.moons);
        }
    }
    assert!(unknown.is_empty(), "{unknown:#?}");
    assert!(timed.len() > 10, "{timed:?}");
    assert!(features.len() > 5, "{features:?}");
}

#[test]
fn what_the_install_lacks_is_listed_once_with_its_mod() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let mut saved = sample();
    assert_eq!(missing(gd, &saved), []);
    let system = &mut saved.system;
    system.star_class = "sc_not_here".to_owned();
    // With a star it lacks, no class can stand in for the system's own.
    system.star.class = "pc_not_here".to_owned();
    system.initializer = "init_not_here".to_owned();
    system.belts[0].kind = "belt_not_here".to_owned();
    system.planets[0].class = "pc_not_here".to_owned();
    system.planets[1].class = "pc_not_here".to_owned();
    system.planets[0].deposits = vec!["d_not_here".to_owned()];
    system.planets[0].modifiers[0].modifier = "mod_not_here".to_owned();
    system.planets[0].modifiers[1].feature = Some("pm_not_here".to_owned());
    system.megastructures = vec![megastructure("mega_not_here", SpecBody::Star)];
    let source = "Far Stars".to_owned();
    saved.mods.insert("pc_not_here".to_owned(), source.clone());
    let item = |kind, key: &str| MissingContent {
        kind,
        key: key.to_owned(),
        source: (key == "pc_not_here").then(|| source.clone()),
    };
    assert_eq!(
        missing(gd, &saved),
        [
            item(MissingKind::StarClass, "sc_not_here"),
            item(MissingKind::PlanetClass, "pc_not_here"),
            item(MissingKind::Deposit, "d_not_here"),
            item(MissingKind::Modifier, "mod_not_here"),
            item(MissingKind::PlanetFeature, "pm_not_here"),
            item(MissingKind::AsteroidBelt, "belt_not_here"),
            item(MissingKind::Megastructure, "mega_not_here"),
        ]
    );
    // Without its megastructure it is a lone add.
    let spec = added(Some(gd), &saved, None);
    assert_eq!(spec.star_class, "sc_not_here");
    let plain = &spec.initializer;
    let init = gd.initializers.get(plain).expect("a layout it has");
    assert_eq!(init.usage.as_deref(), Some("misc_system_init"), "{plain}");
}

#[test]
fn a_star_class_the_install_lacks_gives_way_to_the_one_its_stars_have() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let mut saved = sample();
    saved.system.star_class = "sc_not_here".to_owned();
    let stars = ["pc_g_star", "pc_m_star"].map(str::to_owned);
    let filed = file_star_class(gd, &stars, None).expect("a class").class;
    assert_eq!(added(Some(gd), &saved, None).star_class, filed);
    assert_eq!(missing(gd, &saved), []);
    let card = summary(Some(gd), &saved.system);
    assert_eq!(card.star_classes[0].key, filed);
    assert_eq!(card.notable_classes, [], "its class says it has both stars");
    assert_eq!(added(None, &saved, None).star_class, "sc_not_here");
}

#[test]
fn a_name_reads_as_the_app_shows_it() {
    let key = |key: &str| BodyName::Fixed(key.to_owned());
    let typed = BodyName::Typed("NAME_Sol".to_owned());
    for gd in [None, INSTALL.as_ref()] {
        assert_eq!(name_text(gd, &key("NAME_Sol")), "Sol");
        assert_eq!(name_text(gd, &key("NAME_Not_Here")), "Not Here");
        assert_eq!(name_text(gd, &typed), "NAME_Sol");
    }
}

#[test]
fn a_kept_systems_card_counts_what_it_holds() {
    let mut saved = sample();
    saved.system.planets[0].class = "pc_not_here".to_owned();
    let exactly = |n| Span { min: n, max: n };
    let keys = |features: &[Feature]| -> Vec<String> {
        assert!(features.iter().all(|feature| feature.every));
        features.iter().map(|feature| feature.key.clone()).collect()
    };
    let bare = summary(None, &saved.system);
    assert_eq!(bare.star_classes[0].name, "Sc Binary 1");
    assert_eq!(bare.notable_classes, []);
    let mut cards = vec![bare];
    if let Some(gd) = INSTALL.as_ref() {
        let card = summary(Some(gd), &saved.system);
        assert_ne!(card.star_classes[0].name, "Sc Binary 1");
        assert_eq!(card.named_bodies[1].name, "Proxima Centauri");
        let unknown = &card.notable_classes[0];
        assert_eq!(unknown.key, "pc_not_here");
        assert_eq!(unknown.name, "Pc Not Here");
        cards.push(card);
    }
    for card in cards {
        assert_eq!(card.planets, exactly(2));
        assert_eq!(card.asteroids, exactly(1));
        assert_eq!(card.belts, exactly(saved.system.belts.len() as u32));
        assert_eq!((card.moons, card.max_moons), (Presence::Every, 1));
        assert_eq!(card.rings, Presence::Every);
        assert_eq!(card.in_galaxy, None);
        let named = ["New Hope's End", "NAME_Proxima_Centauri"];
        assert_eq!(keys(&card.named_bodies), named);
        assert_eq!(card.named_bodies[0].name, "New Hope's End");
        let modifiers = [
            "harvested_resources_mining",
            "atmospheric_hallucinogen",
            "drone_deviancy",
        ];
        assert_eq!(keys(&card.modifiers), modifiers);
    }
}

#[test]
fn an_empires_start_gives_way_to_a_plain_layout_of_its_star() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let mut saved = sample();
    saved.system.star_class = "sc_g".to_owned();
    for start in ["sol_system_initializer", "random_empire_init_01"] {
        assert!(gd.initializers.get(start).is_some(), "{start}");
        saved.system.initializer = start.to_owned();
        let spec = added(Some(gd), &saved, None);
        let init = gd.initializers.get(&spec.initializer).expect("a layout");
        assert_eq!(
            init.usage.as_deref(),
            Some("misc_system_init"),
            "{start}: {}",
            spec.initializer
        );
        assert!(!spec.capped);
        assert_eq!(added(Some(gd), &saved, None), spec);
        assert_eq!(added(None, &saved, None).initializer, start);
    }
}

#[test]
fn a_layout_the_install_limits_is_counted() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let limited = gd
        .initializers
        .iter()
        .find(|i| i.max_instances.is_some() && i.usage.as_deref() == Some("misc_system_init"))
        .expect("a limited layout");
    let mut saved = sample();
    saved.system.initializer.clone_from(&limited.name);
    let spec = added(Some(gd), &saved, None);
    assert!(spec.capped);
    assert_eq!(spec.initializer, limited.name);
    assert!(!added(None, &saved, None).capped);
}

#[test]
fn a_new_name_is_typed_and_its_star_follows_it() {
    let mut saved = sample();
    let old = saved.system.name.text().to_owned();
    let named = |name: &str| {
        PrimaryName::Named(GivenName {
            name: BodyName::Typed(name.to_owned()),
            fixed: false,
        })
    };
    saved.system.star_name = named(&old);
    let spec = added(None, &saved, Some("Ian's Rest"));
    assert_eq!((spec.name.as_str(), spec.literal), ("Ian's Rest", true));
    assert_eq!(spec.star_name, named("Ian's Rest"));
    saved.system.star_name = named("Beacon");
    let spec = added(None, &saved, Some("Ian's Rest"));
    assert_eq!(spec.star_name, named("Beacon"));
    let spec = added(None, &saved, None);
    assert_eq!(spec.name, old);
}
