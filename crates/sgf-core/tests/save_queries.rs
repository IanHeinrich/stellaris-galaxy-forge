//! The queries only a save answers, reached through `Session::save`: a scenario is refused
//! once, naming what was asked and its kind, before any of them reads the document.

use sgf_core::message::Message;
use sgf_core::ops::{BodyMarks, MegastructureDismantle, OpError};
use sgf_core::saved_system::LayoutFlags;
use sgf_core::session::{SaveQueries, Session};
use sgf_core::views::DocumentKind;

use crate::common;

type Query = fn(SaveQueries<'_>) -> Result<(), OpError>;

/// Each save query, what a caller asks it for, and the query asked of system 4 or of body 1.
const QUERIES: [(&str, &str, Query); 11] = [
    (
        "megastructure_kind",
        "errors.doing.read_megastructure_type",
        |q| {
            q.megastructure_kind(1);
            Ok(())
        },
    ),
    ("construction_site", "errors.doing.add_ring_world", |q| {
        q.construction_site(4).map(drop)
    }),
    (
        "megastructure_planet_change_description",
        "errors.doing.add_megastructure",
        |q| {
            q.megastructure_planet_change_description("Orchid", 1, None, None, 0)
                .map(drop)
        },
    ),
    (
        "ring_world_clearing",
        "errors.doing.clear_for_ring_world",
        |q| q.ring_world_clearing(4).map(drop),
    ),
    ("ring_world_op", "errors.doing.add_ring_world", |q| {
        q.ring_world_op(4, None, common::examples::finished_ring(), false)
            .map(drop)
    }),
    ("planet_move_targets", "errors.doing.move_planets", |q| {
        q.planet_move_targets(&[1]);
        Ok(())
    }),
    ("planet_move_op", "errors.doing.move_planets", |q| {
        q.planet_move_op(&[1], 4, None).map(drop)
    }),
    ("planet_move_check", "errors.doing.move_planets", |q| {
        q.planet_move_check(&[1], 4, None);
        Ok(())
    }),
    ("copy_bodies", "errors.doing.copy_planets", |q| {
        q.copy_bodies(&[1]).map(drop)
    }),
    ("paste_bodies_op", "errors.doing.paste_planets", |q| {
        q.paste_bodies_op(4, &[], None).map(drop)
    }),
    ("keep_system", "errors.doing.keep_system", |q| {
        q.keep_system(
            4,
            &MegastructureDismantle::default(),
            &LayoutFlags::default(),
            &BodyMarks::default(),
        )
        .map(drop)
    }),
];

fn ask(session: &Session, what: &'static str, query: Query) -> Result<(), OpError> {
    session.save(what).and_then(query)
}

#[test]
fn every_save_query_refuses_a_scenario() {
    let scenario = common::examples::scenario();
    for (name, what, query) in QUERIES {
        let error = ask(&scenario, what, query).expect_err(name);
        assert!(
            matches!(
                error,
                OpError::Unsupported {
                    kind: DocumentKind::Scenario,
                    ..
                }
            ),
            "{name}: {error:?}"
        );
        assert_eq!(
            error.to_string(),
            format!("A scenario doesn't support this: {}.", Message::new(what)),
            "{name}"
        );
    }
}

#[test]
fn every_save_query_refuses_a_save_before_stellaris_4() {
    let older = common::open_3_4();
    for (name, what, query) in QUERIES {
        let error = ask(&older, what, query).expect_err(name);
        assert!(
            error.to_string().contains("Stellaris 4.0 or later"),
            "{name}: {error}"
        );
    }
}
