//! Systems kept in a file with what the install knows of them, and added back.

use std::collections::BTreeSet;

use sgf_core::ops::{BodyName, BodySpec, GivenName, Op, PrimaryName, SystemSpec};
use sgf_core::saved_system::SavedSystem;
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::generate::multi_star::file_star_class;
use sgf_gamedata::generate::summary::{Feature, Presence, Span};
use sgf_gamedata::saved_systems::{
    MissingContent, MissingKind, add_op, keep, megastructures_left, missing, name_text, summary,
};

use crate::common::{self, INSTALL, SAMPLE_4_5_LATE, SAMPLE_4_6_LATE, SPOT, open_4_5, open_4_6};

const TODAY: &str = "2026-12-26";
/// A star of the late 4.5 sample with a Dyson Swarm round it.
const SWARM_STAR: u32 = 629;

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

#[test]
fn a_dyson_swarm_leaves_nothing_on_the_kept_star() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = fitted(SAMPLE_4_5_LATE, gd);
    let details = session.details().expect("details");
    let system = *session
        .graph()
        .order
        .iter()
        .find(|&&id| {
            let raw = details.raw(id);
            raw.is_some_and(|d| d.planets.iter().any(|p| p.id == SWARM_STAR))
        })
        .expect("the star's system");
    let left = megastructures_left(gd, &session, system).expect("what is left");
    assert!(
        left.modifiers.contains(&"dyson_swarm_3_mod".to_owned()),
        "{left:?}"
    );
    assert!(left.variables.is_empty());
    let whole = kept(None, &session, system);
    assert!(modifiers(&whole.system.star).contains(&"dyson_swarm_3_mod"));
    let stripped = kept(Some(gd), &session, system);
    assert!(!modifiers(&stripped.system.star).contains(&"dyson_swarm_3_mod"));
}

/// Every planet an Arc Furnace hides is kept with its own model and without the furnace's deposits.
#[test]
fn a_planet_under_an_arc_furnace_is_kept_as_it_was() {
    let Some(gd) = INSTALL.as_ref() else {
        return;
    };
    let session = fitted(SAMPLE_4_5_LATE, gd);
    let mut whole = 0;
    for &id in &session.graph().order {
        let marked = |saved: &SavedSystem| {
            let json = saved.to_json();
            json.contains("invisible_turret_entity") || json.contains("d_arc_furnace_")
        };
        whole += usize::from(marked(&kept(None, &session, id)));
        assert!(!marked(&kept(Some(gd), &session, id)), "system {id}");
    }
    assert!(whole > 0);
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
        ]
    );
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
