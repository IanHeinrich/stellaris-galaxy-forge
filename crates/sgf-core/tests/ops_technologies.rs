//! An empire's technologies and research on the sample saves: the diff each change writes is
//! snapshotted, the reader and a reload of the edited bytes show it, and undo writes the original
//! bytes back.

use sgf_core::document::Document;
use sgf_core::entity::get_technologies;
use sgf_core::ops::{CurrentResearch, Op, OpError, ResearchArea, TechnologyLevel};
use sgf_core::session::Session;
use sgf_core::views::technologies::{AreaResearch, EmpireTechnologies};

use crate::common;
use common::diff::{consistent_step, plain_report};
use common::{current, holds, open, open_3_4, open_4_5, open_4_6, open_edited};

/// The player empire in every sample.
const PLAYER: u32 = 0;
/// The player's physics research in the 4.4 sample.
const FUSION: &str = "progress=80.04474\n\t\t\t\t\ttechnology=\"tech_fusion_power\"";
/// A special project ahead of it, as late saves write one, with its entry begun.
const PROJECT: &str = "progress=12.5\n\t\t\t\t\tspecial_project=7\n\t\t\t\t\tdate=\t\t\t\t\t\"2206.07.10\"\n\
                       \t\t\t\t}\n\t\t\t\t\n\t\t\t\t{\n\t\t\t\t\t";

/// The 4.4 sample with `research` in place of the player's physics research.
fn rewritten(research: &str) -> Session {
    open_edited(|text| {
        assert!(text.contains(FUSION));
        *text = text.replacen(FUSION, research, 1);
    })
}

fn behind_a_project() -> Session {
    rewritten(&format!("{PROJECT}{FUSION}"))
}

fn set(country: u32, levels: &[(&str, u32)]) -> Op {
    Op::SetTechnologies {
        country,
        technologies: levels
            .iter()
            .map(|&(technology, level)| TechnologyLevel {
                technology: technology.to_owned(),
                level,
            })
            .collect(),
    }
}

fn research(country: u32, area: ResearchArea, new: Option<(&str, f64)>) -> Op {
    Op::SetCurrentResearch {
        country,
        area,
        research: new.map(|(technology, progress)| CurrentResearch {
            technology: technology.to_owned(),
            progress,
        }),
    }
}

fn store(country: u32, area: ResearchArea, points: f64) -> Op {
    Op::SetStoredResearch {
        country,
        area,
        points,
    }
}

fn keep(country: u32, technology: &str, keep: bool) -> Op {
    Op::SetTechnologyOnOffer {
        country,
        technology: technology.to_owned(),
        keep,
    }
}

fn held(doc: &Document, country: u32) -> EmpireTechnologies {
    get_technologies(doc, country)
        .expect("the country")
        .expect("a tech_status")
}

fn level(held: &EmpireTechnologies, technology: &str) -> u32 {
    (held.technologies.iter())
        .find(|each| each.technology == technology)
        .map_or(0, |each| each.level)
}

fn area(held: &EmpireTechnologies, area: ResearchArea) -> &AreaResearch {
    (held.areas.iter())
        .find(|each| each.area == area)
        .expect("every area")
}

/// Round-trip and snapshot `op` on `session`, and return what the country then holds, which a
/// reload of the bytes holds too.
fn change(mut session: Session, op: Op, country: u32, snapshot: &str) -> EmpireTechnologies {
    let result = consistent_step(&mut session, snapshot, op);
    common::snapshot(snapshot, &plain_report(&session, &result));
    let after = held(session.doc(), country);
    let reloaded = Document::from_bytes(current(&session), session.doc().meta().to_vec())
        .expect("index the edit");
    assert_eq!(held(&reloaded, country), after, "{snapshot}");
    after
}

#[test]
fn technologies_go_last_in_the_order_given() {
    let op = set(PLAYER, &[("tech_lasers_2", 1), ("tech_lasers_3", 1)]);
    for (session, snapshot) in [(open_4_6(), "added"), (open_3_4(), "added_3_4")] {
        let after = change(session, op.clone(), PLAYER, snapshot);
        let last: Vec<_> = after.technologies.iter().rev().take(2).collect();
        assert_eq!(last[0].technology, "tech_lasers_3", "{snapshot}");
        assert_eq!(last[1].technology, "tech_lasers_2", "{snapshot}");
        let options = &area(&after, ResearchArea::Physics).options;
        assert!(!options.contains(&"tech_lasers_2".to_owned()), "{snapshot}");
    }
}

#[test]
fn one_gained_leaves_its_queue_options_and_what_is_kept_on_offer() {
    let technology = "tech_planetary_unification";
    let before = held(open().doc(), PLAYER);
    let society = area(&before, ResearchArea::Society);
    assert_eq!(
        society.current.as_ref().expect("research").technology,
        technology
    );
    assert!(before.kept_on_offer.contains(&technology.to_owned()));

    let after = change(
        open(),
        set(PLAYER, &[(technology, 1)]),
        PLAYER,
        "gained_current",
    );
    let society = area(&after, ResearchArea::Society);
    assert_eq!(society.current, None);
    assert!(!society.options.contains(&technology.to_owned()));
    assert!(after.kept_on_offer.is_empty());
    let physics = |held: &EmpireTechnologies| area(held, ResearchArea::Physics).clone();
    assert_eq!(physics(&after), physics(&before), "the other areas stay");
}

#[test]
fn a_special_project_stays_when_the_research_behind_it_goes() {
    let op = set(PLAYER, &[("tech_fusion_power", 1)]);
    let after = change(behind_a_project(), op, PLAYER, "gained_behind_a_project");
    let physics = area(&after, ResearchArea::Physics);
    assert!(physics.special_project);
    assert_eq!(physics.current, None);
}

#[test]
fn a_technology_is_taken_out_and_a_repeatable_one_counts() {
    let after = change(
        open_4_6(),
        set(PLAYER, &[("tech_lasers_1", 0)]),
        PLAYER,
        "removed",
    );
    assert_eq!(level(&after, "tech_lasers_1"), 0);

    let repeatable = "tech_repeatable_weapon_type_energy_damage";
    let mut session = open_4_5();
    session.apply(set(PLAYER, &[(repeatable, 3)])).expect("add");
    session
        .apply(set(PLAYER, &[(repeatable, 12)]))
        .expect("raise");
    assert_eq!(level(&held(session.doc(), PLAYER), repeatable), 12);
    session
        .apply(set(PLAYER, &[(repeatable, 0)]))
        .expect("remove");
    assert!(holds(&session, session.doc().original()));
}

#[test]
fn an_empire_loses_every_technology_and_gains_one() {
    let mut session = open_4_6();
    let all = held(session.doc(), PLAYER).technologies;
    let none: Vec<_> = all
        .iter()
        .map(|each| (each.technology.as_str(), 0))
        .collect();
    session.apply(set(PLAYER, &none)).expect("remove all");
    assert!(held(session.doc(), PLAYER).technologies.is_empty());
    let back: Vec<_> = all
        .iter()
        .map(|each| (each.technology.as_str(), each.level))
        .collect();
    session.apply(set(PLAYER, &back)).expect("put them back");
    assert_eq!(held(session.doc(), PLAYER).technologies, all);
}

#[test]
fn research_starts_switches_and_stops() {
    let physics = ResearchArea::Physics;
    let new = Some(("tech_lasers_2", 100.5));
    for (session, snapshot) in [
        (open_4_6(), "research_begun"),
        (open_3_4(), "research_begun_3_4"),
        (open(), "research_switched"),
    ] {
        let after = change(session, research(PLAYER, physics, new), PLAYER, snapshot);
        let current = area(&after, physics).current.clone().expect("research");
        assert_eq!(
            (current.technology.as_str(), current.progress),
            ("tech_lasers_2", 100.5)
        );
    }
    let after = change(
        open(),
        research(PLAYER, physics, None),
        PLAYER,
        "research_stopped",
    );
    assert_eq!(area(&after, physics).current, None);

    let mut session = open_4_6();
    for area in [
        ResearchArea::Engineering,
        ResearchArea::Physics,
        ResearchArea::Society,
    ] {
        session.apply(research(PLAYER, area, new)).expect("begin");
    }
    let text = common::text(&session);
    let at = |key: &str| text.find(&format!("\t{key}=\n")).expect("a queue");
    assert!(
        at("physics_queue") < at("society_queue"),
        "as the game orders them"
    );
    assert!(at("society_queue") < at("engineering_queue"));
}

#[test]
fn research_behind_a_special_project_changes_alone() {
    let physics = ResearchArea::Physics;
    let more = research(PLAYER, physics, Some(("tech_fusion_power", 2000.0)));
    let after = change(
        behind_a_project(),
        more,
        PLAYER,
        "progress_behind_a_project",
    );
    assert!(area(&after, physics).special_project);

    let mut session = behind_a_project();
    session
        .apply(research(PLAYER, physics, None))
        .expect("stop");
    let again = research(PLAYER, physics, Some(("tech_lasers_2", 0.0)));
    session.apply(again).expect("begin again");
    let after = held(session.doc(), PLAYER);
    let physics = area(&after, physics);
    assert!(physics.special_project);
    let current = physics.current.as_ref().expect("research");
    assert_eq!(current.technology, "tech_lasers_2");
}

#[test]
fn research_not_begun_yet_gains_a_progress_line() {
    let physics = ResearchArea::Physics;
    let session = rewritten("technology=\"tech_fusion_power\"");
    let op = research(PLAYER, physics, Some(("tech_fusion_power", 50.0)));
    let after = change(session, op, PLAYER, "progress_where_there_was_none");
    let current = area(&after, physics).current.clone().expect("research");
    assert_eq!(current.progress, 50.0);
}

#[test]
fn stored_points_change_in_their_own_area() {
    for (area_, snapshot) in [
        (ResearchArea::Physics, "stored_physics"),
        (ResearchArea::Engineering, "stored_engineering"),
    ] {
        let before = held(open().doc(), PLAYER);
        let after = change(open(), store(PLAYER, area_, 5000.0), PLAYER, snapshot);
        for (old, new) in before.areas.iter().zip(&after.areas) {
            let expected = if new.area == area_ {
                5000.0
            } else {
                old.stored
            };
            assert_eq!(new.stored, expected);
        }
    }
}

#[test]
fn a_technology_is_kept_on_offer_and_let_go() {
    let technology = "tech_lasers_3";
    for (session, snapshot) in [(open_4_6(), "kept"), (open_4_5(), "kept_after_another")] {
        let after = change(session, keep(PLAYER, technology, true), PLAYER, snapshot);
        let last = after.kept_on_offer.last().map(String::as_str);
        assert_eq!(last, Some(technology), "{snapshot}");
    }
    let mut session = open_4_6();
    session.apply(keep(PLAYER, technology, true)).expect("keep");
    session
        .apply(keep(PLAYER, technology, false))
        .expect("let go");
    assert!(holds(&session, session.doc().original()));
}

/// One that can be researched again comes up again, so having it is no reason to refuse.
#[test]
fn a_technology_the_empire_has_can_be_kept_among_its_options() {
    let mut session = common::open_4_5();
    session
        .apply(keep(PLAYER, "tech_lasers_1", true))
        .expect("keeps it");
    let kept = held(session.doc(), PLAYER).kept_on_offer;
    assert!(kept.contains(&"tech_lasers_1".to_owned()));
}

#[test]
fn what_changes_nothing_or_makes_no_sense_is_refused() {
    let physics = ResearchArea::Physics;
    let mut session = open_4_6();
    let changes_nothing = [
        set(PLAYER, &[("tech_lasers_1", 1), ("tech_lasers_3", 0)]),
        set(PLAYER, &[]),
        research(PLAYER, physics, None),
        store(PLAYER, physics, 0.0),
    ];
    for op in changes_nothing {
        let refused = session.apply(op.clone()).expect_err("changes nothing");
        assert!(
            matches!(refused, OpError::Unchanged { .. }),
            "{op:?}: {refused:?}"
        );
    }
    let refused = [
        set(PLAYER, &[("tech_lasers_2", 1), ("tech_lasers_2", 2)]),
        set(PLAYER, &[("tech lasers", 1)]),
        set(PLAYER, &[("", 1)]),
        research(PLAYER, physics, Some(("tech_lasers_2", -1.0))),
        research(PLAYER, physics, Some(("tech_lasers_2", f64::NAN))),
        store(PLAYER, physics, -5.0),
        store(PLAYER, physics, f64::INFINITY),
        keep(PLAYER, "tech_lasers_3", false),
        set(4_000_000_000, &[("tech_lasers_2", 1)]),
    ];
    let said: Vec<String> = refused
        .into_iter()
        .map(|op| session.apply(op).expect_err("refused").to_string())
        .collect();
    common::snapshot("refused", &said.join("\n"));
    assert!(holds(&session, session.doc().original()));
}
