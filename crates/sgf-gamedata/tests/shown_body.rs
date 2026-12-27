//! What the window that adds a planet or moon shows and what it places: a planet, a moon and an
//! asteroid give the same system from the same seed, and showing writes nothing.

use crate::common;

use sgf_core::session::Session;
use sgf_core::views::OrbitPlacement;
use sgf_core::views::details::PlanetSummary;
use sgf_gamedata::GameData;
use sgf_gamedata::generate::{
    BodyAsk, BodyLook, PlacedBody, PlacedSystem, body_for_save, body_shown,
};

use common::{INSTALL, open_4_5, written};

/// Meissa, and its fourth planet, of the 4.5 sample.
const MEISSA: u32 = 408;
const MEISSA_IV: u32 = 138;

fn told(gd: &GameData) -> Session {
    let mut session = open_4_5();
    session.set_star_classes(gd.session_star_classes());
    session
}

fn planet(class: &str) -> BodyAsk {
    BodyAsk {
        system: MEISSA,
        parent: None,
        class: Some(class.to_owned()),
        size: None,
        at: OrbitPlacement {
            radius: 170.0,
            angle: 200.0,
        },
        name: None,
        look: Some(BodyLook::default()),
    }
}

fn moon(class: &str) -> BodyAsk {
    BodyAsk {
        parent: Some(MEISSA_IV),
        at: OrbitPlacement {
            radius: 15.0,
            angle: 90.0,
        },
        ..planet(class)
    }
}

fn looking(model: Option<&str>, landscape: Option<&str>, ring: Option<bool>) -> Option<BodyLook> {
    Some(BodyLook {
        model: model.map(str::to_owned),
        landscape: landscape.map(str::to_owned),
        ring,
    })
}

/// The system once `ask` is added to a session of its own, read as the app reads it.
fn placed(gd: &GameData, open: &Session, seed: u64, ask: &BodyAsk) -> PlacedBody {
    let mut session = open.clone();
    let op = body_for_save(gd, &session, seed, ask.clone()).expect("the op");
    let applied = session.apply(op).expect("the body is added");
    let details = session.details().expect("details");
    let node = session.system(ask.system).expect("the system").clone();
    PlacedBody {
        system: PlacedSystem {
            details: gd
                .save_system_details(&details, node.id, &node.star_class)
                .expect("its details"),
            node,
            roll: None,
        },
        body: applied.created.planets[0],
    }
}

/// The landscape the page of the body `ask` places says it has.
fn landscape(gd: &GameData, open: &Session, seed: u64, ask: &BodyAsk) -> Option<String> {
    let mut session = open.clone();
    let op = body_for_save(gd, &session, seed, ask.clone()).expect("the op");
    let body = session
        .apply(op)
        .expect("the body is added")
        .created
        .planets[0];
    let page = sgf_core::entity::get_planet_page(session.doc(), body).expect("its page");
    page.landscape
}

/// The body `ask` shows from `seed`, once what is placed is checked to be the same.
fn assert_shown_as_placed(
    gd: &GameData,
    session: &Session,
    seed: u64,
    ask: &BodyAsk,
) -> PlanetSummary {
    let shown = body_shown(gd, session, seed, ask.clone()).expect("shown");
    assert_eq!(shown, placed(gd, session, seed, ask), "{ask:?}");
    assert_eq!(written(session), "", "showing writes nothing");
    assert!(session.history().undo.is_empty(), "and leaves no step");
    let mut planets = shown.system.details.planets.into_iter();
    planets.find(|p| p.id == shown.body).expect("the new body")
}

#[test]
fn a_planet_a_moon_and_an_asteroid_are_placed_as_they_were_shown() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let session = told(gd);

    let asked = BodyAsk {
        size: Some(17),
        look: looking(Some("ocean_planet_02_entity"), Some("pc_gaia"), Some(true)),
        ..planet("pc_desert")
    };
    let shown = assert_shown_as_placed(gd, &session, 11, &asked);
    assert_eq!(shown.class, "pc_desert");
    assert_eq!(shown.size, Some(17));
    assert_eq!(shown.entity_name.as_deref(), Some("ocean_planet_02_entity"));
    assert_eq!(
        landscape(gd, &session, 11, &asked).as_deref(),
        Some("pc_gaia")
    );
    assert_eq!(shown.ring, Some(true));
    assert_eq!((shown.orbit, shown.parent), (Some(170.0), None));

    let asked = BodyAsk {
        size: Some(8),
        look: looking(None, Some("pc_gaia"), None),
        ..moon("pc_desert")
    };
    let shown = assert_shown_as_placed(gd, &session, 12, &asked);
    assert_eq!((shown.class.as_str(), shown.size), ("pc_desert", Some(8)));
    assert_eq!(
        landscape(gd, &session, 12, &asked).as_deref(),
        Some("pc_gaia")
    );
    assert_eq!(shown.parent, Some(MEISSA_IV));

    let shown = assert_shown_as_placed(gd, &session, 13, &planet("pc_asteroid"));
    assert_eq!((shown.class.as_str(), shown.size), ("pc_asteroid", Some(5)));
    assert!(
        shown.name.key.starts_with("ASTEROID") || shown.name.key.contains('-'),
        "named as an asteroid: {:?}",
        shown.name
    );

    for ask in [planet("pc_desert"), moon("pc_barren")] {
        let random = BodyAsk { class: None, ..ask };
        for seed in 20..24 {
            assert_shown_as_placed(gd, &session, seed, &random);
        }
    }
}

#[test]
fn a_planet_is_placed_as_it_was_shown_without_an_install() {
    let gd = common::sample_install();
    let session = told(gd);
    let class = sgf_gamedata::generate::body_classes(gd, false)
        .first()
        .expect("a class")
        .key
        .clone();
    assert_shown_as_placed(gd, &session, 11, &planet(&class));
}

/// A look with no model of its own takes one of the class's, which the seed picks; a body asked
/// for with no look keeps the first.
#[test]
fn a_random_model_is_one_of_the_class_s_own() {
    let Some(gd) = INSTALL.as_ref() else { return };
    let session = told(gd);
    let model = |seed, ask: BodyAsk| match body_for_save(gd, &session, seed, ask).expect("an op") {
        sgf_core::ops::Op::AddBody { spec, .. } => spec.entity,
        op => panic!("{op:?}"),
    };
    let models: std::collections::BTreeSet<Option<u32>> = (0..60)
        .map(|seed| model(seed, planet("pc_barren")))
        .collect();
    assert_eq!(
        models.into_iter().collect::<Vec<_>>(),
        [Some(0), Some(1), Some(2)]
    );
    let plain = BodyAsk {
        look: None,
        ..planet("pc_barren")
    };
    for seed in 0..10 {
        assert_eq!(model(seed, plain.clone()), None);
    }
}
