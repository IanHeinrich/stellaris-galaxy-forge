//! What the Add a system window shows and what it places: every choice of every group of a save
//! gives the same systems from the same seed, a scenario's shows one roll of the initializer it
//! names, and showing writes nothing.

use std::collections::BTreeSet;

use crate::common;

use sgf_core::document::Document;
use sgf_core::session::Session;
use sgf_core::views::details::BodyRole;
use sgf_gamedata::GameData;
use sgf_gamedata::generate::menu::{document_clusters, special_layouts};
use sgf_gamedata::generate::multi_star::{arrangements, star_types};
use sgf_gamedata::generate::{PlacedSystem, Placing, StarCount, SystemPick, star_classes};
use sgf_gamedata::views::InitializerView;

use common::{INSTALL, SPOT, open_4_5, open_4_6, written};

const SCENARIO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/4.4-early.scenario.txt"
);

/// `session` told of `gd` as the shell tells it.
fn told(mut session: Session, gd: &GameData) -> Session {
    session.set_star_classes(gd.session_star_classes());
    session
}

fn open_scenario() -> Session {
    let doc = Document::load(SCENARIO).expect("load the scenario");
    Session::from_document(None, doc).expect("open the scenario")
}

/// Every star choice of a save's window: random, each star class and each count of stars the
/// install has a layout of.
fn stars(gd: &GameData) -> Vec<Placing> {
    let classes = star_classes(gd).into_iter();
    let arrangements = arrangements(gd);
    let counts = (2..=4)
        .filter(|&count| arrangements.iter().any(|a| a.stars == u32::from(count)))
        .map(|count| StarCount::try_from(count).expect("a count"));
    std::iter::once(SystemPick::Random)
        .chain(classes.map(|star_class| SystemPick::Class { star_class }))
        .chain(counts.map(|count| SystemPick::Stars { count }))
        .map(|pick| Placing::System { pick })
        .collect()
}

/// Every arrangement of the builder, filled with the install's first stars: with planets and filed
/// by its own stars, then without planets and filed under a class of the player's.
fn built(gd: &GameData) -> Vec<Placing> {
    let types = star_types(gd);
    let own = [None, star_classes(gd).into_iter().next()];
    arrangements(gd)
        .iter()
        .flat_map(|arrangement| {
            let stars: Vec<String> = types
                .iter()
                .take(arrangement.stars as usize)
                .map(|star| star.key.clone())
                .collect();
            own.iter().map(move |star_class| SystemPick::Built {
                layout: arrangement.layout.clone(),
                stars: stars.clone(),
                star_class: star_class.clone(),
                planets: star_class.is_none(),
            })
        })
        .map(|pick| Placing::System { pick })
        .collect()
}

/// Every special system and cluster `session`'s window offers.
fn specials(gd: &GameData, session: &Session) -> Vec<Placing> {
    let layouts = special_layouts(gd, session).into_iter();
    let clusters = document_clusters(gd, session).into_iter();
    layouts
        .map(|layout| Placing::System {
            pick: SystemPick::Layout { layout: layout.key },
        })
        .chain(clusters.map(|(cluster, _)| Placing::Cluster {
            cluster: cluster.key.to_owned(),
        }))
        .collect()
}

/// The systems `placing` adds to a session of its own, read as the app reads a system it holds.
fn placed(
    gd: &GameData,
    open: &Session,
    placing: &Placing,
    seed: u64,
    extras: bool,
) -> Vec<PlacedSystem> {
    let mut session = open.clone();
    let op = placing
        .op(gd, &session, seed, SPOT, extras, &[])
        .unwrap_or_else(|e| panic!("{placing:?}: {e}"));
    let applied = session
        .apply(op)
        .unwrap_or_else(|e| panic!("{placing:?}: {e}"));
    let nodes = applied.created.systems.iter();
    let nodes = nodes.map(|&id| session.system(id).expect("added").clone());
    let details = session.details().expect("details");
    nodes
        .map(|node| PlacedSystem {
            details: gd
                .save_system_details(&details, node.id, &node.star_class)
                .expect("its details"),
            node,
            roll: None,
        })
        .collect()
}

/// Each of `choices` shown at a seed of its own, with the anomalies and the rest and without, is
/// what an add from the same seed leaves, and showing it writes nothing.
fn assert_shown_as_placed(gd: &GameData, session: &Session, choices: &[Placing]) {
    for (choice, seed) in choices.iter().zip(11..) {
        for extras in [true, false] {
            let shown = choice
                .shown(gd, session, seed, SPOT, extras)
                .unwrap_or_else(|e| panic!("{choice:?}: {e}"));
            assert!(!shown.is_empty(), "{choice:?} shows a system");
            let placed = placed(gd, session, choice, seed, extras);
            assert_eq!(shown, placed, "{choice:?}, extras {extras}");
        }
    }
    assert_eq!(written(session), "", "showing writes nothing");
    assert!(session.history().undo.is_empty(), "and leaves no step");
}

#[test]
fn what_is_shown_is_what_is_placed_without_an_install() {
    let gd = common::sample_install();
    let save = told(open_4_5(), gd);
    let choices = specials(gd, &save);
    assert!(!choices.is_empty(), "a special system is offered");
    assert_shown_as_placed(gd, &save, &choices);
}

#[test]
fn what_is_shown_is_what_is_placed_in_every_group_of_a_save() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let session = told(open_4_6(), gd);
    let choices = [stars(gd), specials(gd, &session)].concat();
    assert!(
        choices
            .iter()
            .any(|choice| matches!(choice, Placing::Cluster { .. })),
        "a cluster among them"
    );
    assert_shown_as_placed(gd, &session, &choices);
}

/// The choice of initializer `key`.
fn layout(key: &str) -> Placing {
    let layout = key.to_owned();
    Placing::System {
        pick: SystemPick::Layout { layout },
    }
}

fn shown(gd: &GameData, session: &Session, choice: &Placing, seed: u64) -> Vec<PlacedSystem> {
    choice
        .shown(gd, session, seed, SPOT, true)
        .unwrap_or_else(|e| panic!("{choice:?}: {e}"))
}

/// Whether `view` says `system` can hold as many planets and asteroids as it shows.
fn holds(view: &InitializerView, system: &PlacedSystem) -> bool {
    let planets = system.details.planets.iter();
    let shown = planets.filter(|p| p.role == BodyRole::Planet).count() as u32;
    let (planets, asteroids) = (view.planet_span, view.asteroid_span);
    (planets.min + asteroids.min..=planets.max + asteroids.max).contains(&shown)
}

/// Every initializer of `gd` but `undrawn`, shown twice from one seed and from others: a few for
/// one that never varies, and enough for a rare ring for one that does.
fn assert_examples(gd: &GameData, undrawn: &[&str]) {
    let session = told(open_scenario(), gd);
    let views = InitializerView::all(gd);
    assert_eq!(views.len(), gd.initializers.iter().count());
    for view in views.iter().filter(|v| !undrawn.contains(&v.name.as_str())) {
        let choice = layout(&view.name);
        let first = shown(gd, &session, &choice, 1);
        assert_eq!(first, shown(gd, &session, &choice, 1), "{}", view.name);
        let [system] = first.as_slice() else {
            panic!("{} is one system", view.name)
        };
        assert_eq!(system.node.initializer, view.name);
        let left: Vec<&str> = system
            .details
            .planets
            .iter()
            .filter(|p| p.drawn || p.spawn.is_some())
            .map(|p| p.class.as_str())
            .collect();
        assert!(left.is_empty(), "{} leaves {left:?} to the roll", view.name);
        assert!(holds(view, system), "{}: {:?}", view.name, view.planet_span);
        let ids: Vec<u32> = system.details.planets.iter().map(|p| p.id).collect();
        let roll = system.roll.as_ref().expect("a roll");
        assert!(roll.bodies.iter().map(|b| b.id).eq(ids), "{}", view.name);
        let seeds = if view.varies { 2..400 } else { 2..6 };
        let differs = seeds.into_iter().any(|seed| {
            let other = &shown(gd, &session, &choice, seed)[0];
            (&other.details, &other.roll, &other.node.star_class)
                != (&system.details, &system.roll, &system.node.star_class)
        });
        assert_eq!(differs, view.varies, "{} varies", view.name);
    }
    assert_eq!(written(&session), "", "showing writes nothing");
    assert!(session.history().undo.is_empty(), "and leaves no step");
}

/// The one left out puts a star of another class first, which the roll refuses.
#[test]
fn an_example_is_one_roll_of_its_initializer_without_an_install() {
    let (_dir, gd) = common::hand_written(&common::layouts::FILES);
    assert_examples(&gd, &["fx_mismatch"]);
}

/// The five left out write a body whose class the install does not define, so their examples
/// stay as the initializer states them.
#[test]
fn an_example_is_one_roll_of_every_initializer_of_the_install() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let undefined = [
        "ai_titawin_init",
        "example_initializer",
        "example_neighbor",
        "init_sol_geocentric",
        "titawin_init",
    ];
    assert_examples(gd, &undefined);
}

/// The classes an empire's species would decide, as a file writes them.
const IDEAL: [&str; 2] = ["ideal_planet_class", "ideal_design_class"];

/// The class of each world of `view` an empire's species decides, over 20 rolls.
fn homes(gd: &GameData, view: &InitializerView) -> BTreeSet<String> {
    let session = told(open_scenario(), gd);
    let written = |class: &str| IDEAL.contains(&class);
    let bodies = gd
        .scenario_system_details(0, &view.name, None, &[])
        .expect("defined");
    let ids: Vec<u32> = bodies
        .planets
        .iter()
        .filter(|p| written(&p.class))
        .map(|p| p.id)
        .collect();
    (0..20)
        .flat_map(|seed| {
            shown(gd, &session, &layout(&view.name), seed)
                .remove(0)
                .details
                .planets
        })
        .filter(|planet| ids.contains(&planet.id))
        .map(|planet| planet.class)
        .collect()
}

/// A home about the second star, of an initializer the roll can build and of one it can't.
#[test]
fn an_example_puts_an_empires_home_on_a_class_one_starts_on() {
    let mut files = common::layouts::FILES.to_vec();
    files.push((
        "common/planet_classes/01_starts.txt",
        "pc_shore = {\n\tinitial = yes\n\tmin_distance_from_sun = 60\n\tmax_distance_from_sun = 100\n\tspawn_odds = 1\n\tcolonizable = yes\n\tplanet_size = { min = 12 max = 20 }\n}\n\
         pc_steppe = {\n\tinitial = yes\n\tmin_distance_from_sun = 60\n\tmax_distance_from_sun = 100\n\tspawn_odds = 1\n\tcolonizable = yes\n\tplanet_size = { min = 12 max = 20 }\n}\n\
         pc_vessel = {\n\tinitial = yes\n\tis_artificial_planet = yes\n\tcolonizable = yes\n\tplanet_size = { min = 12 max = 20 }\n}\n",
    ));
    let start = |key: &str, extra: &str| {
        format!(
            "{key} = {{\n\tclass = sc_sun\n\tusage = custom_empire\n\
             \tplanet = {{ class = star orbit_distance = 0 }}\n{extra}\
             \tplanet = {{\n\t\tclass = pc_hole orbit_distance = 70\n\
             \t\tplanet = {{ class = ideal_planet_class orbit_distance = 20 home_planet = yes }}\n\t}}\n}}\n"
        )
    };
    let text = start("fx_start", "")
        + &start(
            "fx_start_odd",
            "\tplanet = { class = pc_mystery orbit_distance = 10 }\n",
        );
    files.push(("common/solar_system_initializers/01_fx.txt", &text));
    let (_dir, gd) = common::hand_written(&files);
    let views = InitializerView::all(&gd);
    let starts = BTreeSet::from(["pc_shore".to_owned(), "pc_steppe".to_owned()]);
    for key in ["fx_start", "fx_start_odd"] {
        let view = views.iter().find(|v| v.name == key).expect(key);
        assert_eq!(homes(&gd, view), starts, "{key}");
    }
}

#[test]
fn every_empire_start_of_the_install_shows_a_home_an_empire_starts_on() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let mut starts = 0;
    for view in InitializerView::all(gd) {
        for class in homes(gd, &view) {
            starts += 1;
            let def = gd
                .bodies
                .planet_classes
                .get(&class)
                .unwrap_or_else(|| panic!("{}: {class}", view.name));
            assert!(def.initial && def.can_be_drawn(), "{}: {class}", view.name);
        }
    }
    assert!(starts > 0);
}

#[test]
fn a_scenario_shows_every_system_of_a_cluster_and_a_random_pick() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let session = told(open_scenario(), gd);
    let clusters = document_clusters(gd, &session);
    assert!(!clusters.is_empty(), "a cluster is offered");
    for (cluster, plan) in clusters {
        let choice = Placing::Cluster {
            cluster: cluster.key.to_owned(),
        };
        let systems = shown(gd, &session, &choice, 7);
        let layouts: Vec<&str> = systems
            .iter()
            .map(|s| s.node.initializer.as_str())
            .collect();
        assert_eq!(layouts, plan.layouts, "{}", cluster.key);
    }
    let random = Placing::System {
        pick: SystemPick::Random,
    };
    let picked: Vec<String> = (0..20)
        .map(|seed| {
            shown(gd, &session, &random, seed)[0]
                .node
                .initializer
                .clone()
        })
        .collect();
    let usages: Vec<Option<&str>> = picked
        .iter()
        .map(|key| gd.initializers.get(key).expect("defined").usage.as_deref())
        .collect();
    assert_eq!(usages, [Some("misc_system_init"); 20]);
    assert!(picked.iter().any(|key| *key != picked[0]), "{picked:?}");
}

#[test]
fn what_the_builder_shows_is_what_it_places() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let session = told(open_4_6(), gd);
    let choices = built(gd);
    assert!(!choices.is_empty(), "the install has arrangements");
    assert_shown_as_placed(gd, &session, &choices);
}
