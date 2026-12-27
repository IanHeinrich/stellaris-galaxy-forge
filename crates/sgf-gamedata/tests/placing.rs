//! What the Add a system window shows and what it places: every choice of every group, in a save
//! and in a scenario, gives the same systems from the same seed, and showing writes nothing.

use crate::common;

use sgf_core::document::Document;
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::generate::menu::{document_clusters, special_layouts};
use sgf_gamedata::generate::multi_star::{arrangements, star_types};
use sgf_gamedata::generate::{PlacedSystem, Placing, StarCount, SystemPick, star_classes};
use sgf_gamedata::scripts::ScenarioSystem;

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
    if session.kind() == sgf_core::views::DocumentKind::Save {
        let details = session.details().expect("details");
        return nodes
            .map(|node| PlacedSystem {
                details: gd
                    .save_system_details(&details, node.id, &node.star_class)
                    .expect("its details"),
                node,
                roll: None,
            })
            .collect();
    }
    let owners = ScenarioSystem::of_session(&session, |systems, _| gd.scenario_owners(systems));
    nodes
        .map(|node| PlacedSystem {
            details: gd
                .scenario_system_details(node.id, &node.initializer, Some(&owners), &[])
                .expect("its details"),
            roll: Some(gd.system_roll(node.id, &node.initializer, &node.star_class, 0, 500.0)),
            node,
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
    let scenario = told(open_scenario(), gd);
    for session in [&save, &scenario] {
        let choices = specials(gd, session);
        assert!(!choices.is_empty(), "a special system is offered");
        assert_shown_as_placed(gd, session, &choices);
    }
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

#[test]
fn what_is_shown_is_what_is_placed_in_every_group_of_a_scenario() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let session = told(open_scenario(), gd);
    let choices = specials(gd, &session);
    assert!(
        choices
            .iter()
            .any(|choice| matches!(choice, Placing::Cluster { .. })),
        "a cluster among them"
    );
    assert_shown_as_placed(gd, &session, &choices);
}

#[test]
fn what_the_builder_shows_is_what_it_places() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let session = told(open_4_6(), gd);
    let choices = built(gd);
    assert!(!choices.is_empty(), "the install has arrangements");
    assert_shown_as_placed(gd, &session, &choices);
}
