//! What is found in a system kept in a file, its anomalies and dig sites and the flags its layout
//! sets, against a hand-written install: kept, shown on its card, added back, and left out where
//! the install lacks them.

use sgf_core::ops::{Op, SpecBody};
use sgf_core::saved_system::{KeptDigSite, SavedSystem};
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::generate::special_op;
use sgf_gamedata::generate::summary::{Planting, PlantingKind};
use sgf_gamedata::saved_systems::{MissingContent, MissingKind, add_op, keep, missing, summary};

use crate::common;
use common::generate::FILES;
use common::{SPOT, hand_written, members, names, open_4_5};

const DUG: &str = "fx_dug_system = {
	class = rl_single
	usage = misc_system_init
	usage_odds = 5
	max_instances = 1
	flags = { fx_star_flag }
	planet = { count = 1 class = star orbit_distance = 0 }
	change_orbit = 40
	planet = {
		count = 1
		class = pc_rock
		orbit_distance = 40
		init_effect = {
			set_planet_flag = fx_planet_flag
			add_anomaly = { category = FX_CAT }
			create_archaeological_site = site_fx
		}
	}
}
";
const PLANET: SpecBody = SpecBody::Planet { index: 0 };

fn install(more: &[(&'static str, &'static str)]) -> (tempfile::TempDir, GameData) {
    let mut files = FILES.to_vec();
    files.push(("common/solar_system_initializers/01_dug.txt", DUG));
    files.push((
        "common/defines/01_fx.txt",
        "NGameplay = { ARCHAEOLOGICAL_SITE_DISCOVERY_DAYS = 45 }\n",
    ));
    files.extend(more);
    hand_written(&files)
}

const FINDS: [(&str, &str); 2] = [
    ("common/anomalies/fx.txt", "FX_CAT = { level = 2 }\n"),
    (
        "common/archaeological_site_types/fx.txt",
        "site_fx = { stages = 1 stage = { difficulty = 2 icon = GFX_fx event = fx.1 } }\n",
    ),
];

fn fitted(gd: &GameData) -> Session {
    let mut session = open_4_5();
    GameData::fit(Some(gd), &mut session);
    session
}

/// The save with `fx_dug_system` added to it, and that system kept with `keeper`.
fn dug(gd: &GameData, keeper: Option<&GameData>) -> (Session, SavedSystem) {
    let mut session = fitted(gd);
    let op = special_op(gd, &session, 1, SPOT, "fx_dug_system", true, &[]).expect("the op");
    let id = session.apply(op).expect("the add").created.systems[0];
    let (saved, left) = keep(keeper, &session, id, "2026-12-30".to_owned()).expect("kept");
    assert_eq!(left, []);
    (session, saved)
}

fn added(gd: Option<&GameData>, session: &Session, saved: &SavedSystem) -> Op {
    add_op(gd, session, saved, SPOT, None, &[]).expect("an op")
}

#[test]
fn a_kept_systems_finds_are_added_as_nobody_has_touched_them() {
    let (_dir, gd) = install(&FINDS);
    let (_, saved) = dug(&gd, Some(&gd));
    let system = &saved.system;
    assert_eq!(system.flags, ["fx_star_flag"]);
    assert_eq!(system.planets[0].flags, ["fx_planet_flag"]);
    assert_eq!(system.anomalies[0].category, "FX_CAT");
    assert_eq!(system.anomalies[0].body, PLANET);
    let site_type = "site_fx".to_owned();
    let body = PLANET;
    assert_eq!(system.dig_sites, [KeptDigSite { body, site_type }]);
    assert_eq!(missing(&gd, &saved), []);

    let planting = |kind, key: &str, name: &str| Planting {
        kind,
        key: key.to_owned(),
        name: name.to_owned(),
    };
    let finds = [
        planting(PlantingKind::Anomaly, "FX_CAT", "FX CAT"),
        planting(PlantingKind::DigSite, "site_fx", "Site Fx"),
    ];
    for install in [Some(&gd), None] {
        assert_eq!(summary(install, system).comes_with, finds);
    }

    let mut fresh = fitted(&gd);
    let op = added(Some(&gd), &fresh, &saved);
    let site = members(&op).into_iter().find_map(|op| match op {
        Op::AddDigSite {
            difficulty, days, ..
        } => Some((*difficulty, *days)),
        _ => None,
    });
    assert_eq!(site, Some((2, Some(45))));
    let id = fresh.apply(op).expect("the add").created.systems[0];
    let again = keep(Some(&gd), &fresh, id, saved.saved.clone()).expect("kept");
    assert_eq!(again.0.system, saved.system);
}

#[test]
fn flags_are_kept_only_when_the_install_says_the_layout_sets_them() {
    let (_dir, gd) = install(&FINDS);
    let (_, saved) = dug(&gd, None);
    assert!(saved.system.flags.is_empty());
    assert!(saved.system.planets[0].flags.is_empty());
    assert_eq!(saved.system.anomalies.len(), 1);
}

/// A flag can say that a megastructure made a planet, which a file from another player may not.
#[test]
fn a_flag_the_layout_does_not_set_is_left_out_of_the_add() {
    let (_dir, gd) = install(&FINDS);
    let (_, mut saved) = dug(&gd, Some(&gd));
    let session = fitted(&gd);
    saved.system.flags.push("fx_event_flag".to_owned());
    saved.system.star.flags.push("megastructure".to_owned());
    let planet = &mut saved.system.planets[0].flags;
    planet.push("megastructure".to_owned());
    let flags = |gd, saved: &SavedSystem| {
        let op = added(gd, &session, saved);
        let Op::AddSystemFromSpec { spec } = members(&op)[0] else {
            panic!("the add first");
        };
        let bodies = [&spec.star, &spec.planets[0]].map(|body| body.flags.clone());
        (spec.flags.clone(), bodies)
    };
    let one = |flag: &str| vec![flag.to_owned()];
    let set = (one("fx_star_flag"), [vec![], one("fx_planet_flag")]);
    assert_eq!(flags(Some(&gd), &saved), set);
    assert_eq!(flags(None, &saved), (vec![], [vec![], vec![]]));
    saved.system.initializer = "fx_not_here".to_owned();
    assert_eq!(flags(Some(&gd), &saved), (vec![], [vec![], vec![]]));
}

#[test]
fn a_find_the_install_lacks_is_listed_and_left_out() {
    let (_dir, gd) = install(&FINDS);
    let (_, saved) = dug(&gd, Some(&gd));
    let (_bare_dir, bare) = install(&[]);
    let lacks = |kind, key: &str| MissingContent {
        kind,
        key: key.to_owned(),
        source: None,
    };
    assert_eq!(
        missing(&bare, &saved),
        [
            lacks(MissingKind::Anomaly, "FX_CAT"),
            lacks(MissingKind::DigSite, "site_fx"),
        ]
    );
    assert_eq!(summary(Some(&bare), &saved.system).comes_with, []);
    let finds = |gd: Option<&GameData>| -> Vec<&str> {
        let session = fitted(gd.unwrap_or(&bare));
        let mut ops = names(&added(gd, &session, &saved));
        ops.retain(|name| ["AddAnomaly", "AddDigSite"].contains(name));
        ops
    };
    assert_eq!(finds(Some(&bare)), Vec::<&str>::new());
    // Without an install nothing says how hard a site is to dig.
    assert_eq!(finds(None), ["AddAnomaly"]);
}

/// A mod can make a star of a class with a planet's name, and the game digs on no star.
#[test]
fn a_dig_site_on_what_the_install_calls_a_star_is_left_out() {
    let (_dir, gd) = install(&FINDS);
    let (_, mut saved) = dug(&gd, Some(&gd));
    saved.system.planets[0].class = "pc_lamp".to_owned();
    let mut files = FINDS.to_vec();
    files.push((
        "common/planet_classes/01_lamp.txt",
        "pc_lamp = {\n\tstar = yes\n\tplanet_size = 20\n}\n",
    ));
    files.push((
        "common/star_classes/01_lamp.txt",
        "sc_lamp = {\n\tclass = lamp\n\tplanet = { key = pc_lamp }\n}\n",
    ));
    let (_lamp_dir, lamp) = install(&files);
    let op = added(Some(&lamp), &fitted(&lamp), &saved);
    assert!(!names(&op).contains(&"AddDigSite"), "{:?}", names(&op));
    let op = added(Some(&gd), &fitted(&gd), &saved);
    assert!(names(&op).contains(&"AddDigSite"), "{:?}", names(&op));
}
