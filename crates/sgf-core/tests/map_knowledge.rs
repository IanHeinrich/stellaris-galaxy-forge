//! What an empire knows of the map and which empires surveyed a body, on the samples, each read
//! again as an edit and its undo leave it, and the op that surveys whole systems.

use sgf_core::entity::{EntityAddr, EntityKind, get_planet_page};
use sgf_core::ops::{Op, OpError};
use sgf_core::session::Session;
use sgf_core::views::{GalaxyView, MapKnowledge};

use crate::common;
use common::{current, open, open_3_4, open_4_5, open_4_6};

const PLAYER: u32 = 0;

fn surveyors(session: &Session, body: u32) -> Vec<u32> {
    let page = get_planet_page(session.doc(), body).unwrap_or_else(|e| panic!("{body}: {e}"));
    page.surveyors
}

fn knowledge(session: &Session, country: u32) -> MapKnowledge {
    session.map_knowledge(country, None).expect("a country")
}

fn survey(body: u32, surveyed: bool) -> Op {
    Op::SetSurveyed {
        country: PLAYER,
        body,
        surveyed,
        marks: None,
    }
}

/// Body 749 of the 4.4 sample names country 17 as its first surveyor, and body 16 of the 4.5
/// one is of country 1's home system, which it lists though the body names nobody.
#[test]
fn a_page_lists_every_empire_whose_list_holds_the_body_as_edits_leave_the_lists() {
    let mut session = open();
    let opened = surveyors(&session, 749);
    assert!(opened.contains(&17) && !opened.contains(&PLAYER));

    let result = session.apply(survey(749, true)).expect("survey");
    let edit = session.edit_result(result);
    let country = EntityAddr::new(EntityKind::Country, PLAYER);
    assert_eq!(
        edit.touched_entities,
        [country],
        "the planet names country 17"
    );
    assert_eq!(surveyors(&session, 749), [&[PLAYER], &opened[..]].concat());
    session.undo().expect("undo");
    assert_eq!(surveyors(&session, 749), opened);
    session.redo().expect("redo");
    assert!(surveyors(&session, 749).contains(&PLAYER));

    let mut session = open_4_5();
    let page = get_planet_page(session.doc(), 16).expect("the star");
    assert_eq!((page.surveyed_by, page.surveyors), (None, vec![1]));
    session.apply(survey(585, true)).expect("survey");
    assert_eq!(surveyors(&session, 585), [PLAYER]);
    session.apply(survey(585, false)).expect("unsurvey");
    assert!(surveyors(&session, 585).is_empty());
}

#[test]
fn a_map_known_whole_counts_every_system_and_body() {
    for (mut session, name) in [(open_4_5(), "4.5"), (open_4_6(), "4.6"), (open(), "4.4")] {
        let opened = knowledge(&session, PLAYER);
        assert_eq!(opened.systems as usize, session.graph().order.len());
        assert!(0 < opened.systems_visited && opened.systems_visited < opened.systems);
        assert!(0 < opened.bodies_surveyed && opened.bodies_surveyed < opened.bodies);

        let systems = session.graph().order.clone();
        let op = session.survey_op(PLAYER, &systems, true).expect("the op");
        let surveyed = session.apply(op).expect("survey the galaxy");
        let told = surveyed.entry.description.to_string().replace(',', "");
        let new = opened.bodies - opened.bodies_surveyed;
        assert!(told.contains(&format!("{new} bodies")), "{name}: {told}");
        let reveal = Op::AddVisitedSystems {
            country: PLAYER,
            systems,
        };
        session.apply(reveal).expect("reveal the galaxy");
        let whole = MapKnowledge {
            systems_visited: opened.systems,
            bodies_surveyed: opened.bodies,
            anomalies_waiting: 0,
            ..opened
        };
        assert_eq!(knowledge(&session, PLAYER), whole, "{name}");

        session.undo().expect("undo the reveal");
        session.undo().expect("undo the surveys");
        assert_eq!(knowledge(&session, PLAYER), opened, "{name}");
        assert!(current(&session) == session.doc().original(), "{name}");
    }
    assert!(matches!(
        open_4_5().map_knowledge(999_999, None),
        Err(OpError::UnknownCountry(999_999))
    ));
    let old = knowledge(&open_3_4(), PLAYER);
    assert!(old.systems_visited > 0);
    assert_eq!(old.bodies_surveyed, 0, "3.4 lists its surveys another way");
}

#[test]
fn a_count_of_some_systems_follows_their_surveys_visits_and_anomalies() {
    let mut session = open_4_5();
    let system = session.graph().order.iter().copied().find(|&system| {
        let bodies = common::planet_ids(&session, system);
        let page = |&body: &u32| get_planet_page(session.doc(), body).expect("a planet");
        bodies.len() > 1
            && bodies
                .iter()
                .map(page)
                .all(|page| page.anomaly.is_none() && !page.surveyors.contains(&PLAYER))
    });
    let system = system.expect("a system the player hasn't surveyed, with no anomaly");
    let bodies = common::planet_ids(&session, system);
    let count = |session: &Session| {
        let read = session.map_knowledge(PLAYER, Some(&[system]));
        let read = read.expect("the player");
        assert_eq!((read.systems, read.bodies as usize), (1, bodies.len()));
        (read.bodies_surveyed, read.anomalies_waiting)
    };
    assert_eq!(count(&session), (0, 0));

    let category = "asteroid_uninhabitable_category".to_owned();
    let anomaly = |found_by| Op::AddAnomaly {
        body: bodies[1],
        category: category.clone(),
        found_by,
    };
    let applied = session.apply(anomaly(None)).expect("an anomaly");
    let edit = session.edit_result(applied);
    assert_eq!(edit.details_stale, [system]);
    assert_eq!(count(&session), (0, 1));
    session.undo().expect("undo");
    assert_eq!(count(&session), (0, 0));
    session.redo().expect("redo");
    assert_eq!(count(&session), (0, 1));

    session.apply(survey(bodies[1], true)).expect("survey");
    assert_eq!(count(&session), (1, 0), "a surveyed body isn't passed over");
    session.apply(survey(bodies[1], false)).expect("unsurvey");
    assert_eq!(count(&session), (0, 1));

    let unknown = session.map_knowledge(PLAYER, Some(&[999_999]));
    assert!(matches!(unknown, Err(OpError::UnknownSystem(999_999))));
}

#[test]
fn surveying_systems_takes_every_body_they_list() {
    let session = open_4_5();
    let expected: Vec<u32> = [12, 1]
        .into_iter()
        .flat_map(|system| common::planet_ids(&session, system))
        .collect();
    let op = session.survey_op(PLAYER, &[12, 1], false).expect("the op");
    let Op::SetSurveyedBodies {
        country: PLAYER,
        bodies,
        surveyed: false,
    } = op
    else {
        panic!("{op:?}");
    };
    assert_eq!(bodies, expected);

    let alone = session.graph().order.iter().find_map(|&system| {
        match common::planet_ids(&session, system)[..] {
            [body] => Some((system, body)),
            _ => None,
        }
    });
    let (system, body) = alone.expect("a system of one body");
    let op = session.survey_op(PLAYER, &[system], true).expect("the op");
    assert_eq!(op, survey(body, true));

    let unknown = session.survey_op(PLAYER, &[999_999], true);
    assert!(matches!(unknown, Err(OpError::UnknownSystem(999_999))));
    let scenario = common::examples::scenario();
    let refused = scenario
        .survey_op(PLAYER, &[0], true)
        .expect_err("a scenario");
    assert!(
        matches!(refused, OpError::Unsupported { .. }),
        "{refused:?}"
    );
}

#[test]
fn the_galaxy_names_its_players() {
    let galaxy = GalaxyView::from(open_4_5().graph());
    assert_eq!(galaxy.player_country, Some(0));
    assert_eq!(galaxy.player_countries, [0]);
    let galaxy = GalaxyView::from(common::examples::scenario().graph());
    assert_eq!(galaxy.player_country, None);
    assert!(galaxy.player_countries.is_empty());
}
