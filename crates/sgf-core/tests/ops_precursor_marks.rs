//! What `AddPrecursor` sets on its planet beside the start, the survey and the
//! `prevent_anomaly` bit, on the 4.6 sample: a removal takes back what an add of the session
//! set, whatever was undone and redone between, and leaves what another start still needs,
//! what another edit surveyed and what the file held when it was opened.

use sgf_core::entity::EntityKind;
use sgf_core::message::Message;
use sgf_core::ops::{Op, PrecursorStart, SystemSpec};
use sgf_core::session::Session;

use crate::common;
use common::diff::consistent_step;
use common::edit::{insert_after, planet_text};
use common::examples::meissa_v;
use common::examples::precursors::{
    adakkaria_start, add_on, baol_start, jinxon_start, remove_on, zroni_start,
};
use common::line_diff::line_diff;
use common::spec::mura;
use common::{SAMPLE_4_6, entity_text, open_4_6, open_edited_sample, planet_ids, reopened, text};

/// A barren planet with no flags, site, anomaly, `binary_flags` or `surveyed_by`, another
/// such planet, and their system.
const PLANET: u32 = 62;
const OTHER_PLANET: u32 = 61;
const SYSTEM: u32 = 467;
const OTHER_EMPIRE: u32 = 1;

/// A precursor's region flag, its name and the start its intro leaves.
type Start = (&'static str, &'static str, fn() -> PrecursorStart);

const BAOL: Start = ("precursor_baol_1", "Baol", baol_start);
const ZRONI: Start = ("precursor_zroni_1", "Zroni", zroni_start);
const JINXON: Start = ("precursor_inetian", "Jinxon", jinxon_start);
const ADAKKARIA: Start = ("precursor_adakkaria", "adAkkaria", adakkaria_start);

fn add(country: u32, start: Start) -> Op {
    add_to(PLANET, country, start)
}

fn add_to(body: u32, country: u32, (key, name, start): Start) -> Op {
    add_on(country, key, name, start(), Some(body))
}

/// The removal as the app sends it, which names no planet.
fn remove(country: u32, (key, name, start): Start) -> Op {
    remove_on(country, key, name, start(), None)
}

fn survey(country: u32, surveyed: bool) -> Op {
    Op::SetSurveyed {
        country,
        body: PLANET,
        surveyed,
    }
}

/// The survey of the whole of [`SYSTEM`] as the app sends it.
fn survey_system(session: &Session, country: u32, surveyed: bool) -> Op {
    (session.survey_op(country, &[SYSTEM], surveyed)).expect("the survey's op")
}

/// The Baol start's dig site on `body`, added by hand.
fn baol_site(body: u32) -> Op {
    let site = baol_start().planet.dig_site.expect("a site");
    Op::AddDigSite {
        body,
        site_type: site.site_type,
        difficulty: site.difficulty,
    }
}

/// The Jinxon start's anomaly on `body`, added by hand.
fn jinxon_anomaly(body: u32) -> Op {
    Op::AddAnomaly {
        body,
        category: jinxon_start().planet.anomaly.expect("an anomaly"),
    }
}

/// The 4.6 sample with `ops` applied.
fn after(ops: impl IntoIterator<Item = Op>) -> Session {
    let mut session = open_4_6();
    apply(&mut session, ops);
    session
}

fn apply(session: &mut Session, ops: impl IntoIterator<Item = Op>) {
    for op in ops {
        let sent = format!("{op:?}");
        (session.apply(op)).unwrap_or_else(|e| panic!("{sent}: {e}"));
    }
}

fn undo(session: &mut Session, edits: usize) {
    for _ in 0..edits {
        session.undo().expect("undo").expect("an edit");
    }
}

/// Assert that `session` holds what `expected` does.
#[track_caller]
fn assert_same(session: &Session, expected: &Session, what: &str) {
    let (held, wanted) = (text(session), text(expected));
    let diff = || line_diff(&wanted, &held, ("wanted", "held"));
    assert!(held == wanted, "{what}: {}", diff());
}

#[test]
fn a_removal_leaves_the_save_as_the_add_found_it() {
    let opened = open_4_6();
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let name = start.1;
        let mut session = after([add(0, start)]);
        let added = session.clone();
        apply(&mut session, [remove(0, start)]);
        assert_same(&session, &opened, name);

        undo(&mut session, 1);
        assert_same(&session, &added, name);
        session.redo().expect("redo").expect("the removal");
        assert_same(&session, &opened, name);
        undo(&mut session, 2);
        session.redo().expect("redo").expect("the add");
        apply(&mut session, [remove(0, start)]);
        assert_same(&session, &opened, name);
    }
}

/// The second add finds the planet surveyed by the player and sets nothing; undone, the
/// first add's marks are the ones a removal takes back again.
#[test]
fn an_add_undone_leaves_the_marks_of_the_one_before_it() {
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let mut session = after([add(0, start), remove(0, start), survey(0, true)]);
        let surveyed = session.clone();
        apply(&mut session, [add(0, start), remove(0, start)]);
        assert_same(&session, &surveyed, start.1);

        // Back to the first add.
        undo(&mut session, 4);
        apply(&mut session, [remove(0, start)]);
        assert_same(&session, &open_4_6(), start.1);
    }
}

/// The marks are as they were after a batch that is refused at its second edit.
#[test]
fn a_refused_batch_leaves_the_marks_alone() {
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let mut session = after([add(0, start)]);
        let batch = Op::Batch {
            description: Message::text("Twice"),
            ops: vec![remove(0, start), remove(0, start)],
        };
        session.apply(batch).expect_err("the second removal");
        apply(&mut session, [remove(0, start)]);
        assert_same(&session, &open_4_6(), start.1);
    }
}

/// The marks go with the last start that needs them: with the first gone, the save is as the
/// second alone leaves it.
#[test]
fn a_mark_two_starts_need_goes_with_the_second() {
    for (one, other) in [
        ((0, BAOL), (0, JINXON)),
        ((0, ZRONI), (0, ADAKKARIA)),
        ((0, BAOL), (OTHER_EMPIRE, JINXON)),
        ((0, ZRONI), (OTHER_EMPIRE, ADAKKARIA)),
    ] {
        for ((a, first), (b, second)) in [(one, other), (other, one)] {
            let what = format!("{} of {a} before {} of {b}", first.1, second.1);
            let mut session = after([add(a, first), add(b, second), remove(a, first)]);
            assert_same(&session, &after([add(b, second)]), &what);
            apply(&mut session, [remove(b, second)]);
            assert_same(&session, &open_4_6(), &what);

            let mut session = after([add(a, first), add(b, second), remove(b, second)]);
            assert_same(&session, &after([add(a, first)]), &what);
            apply(&mut session, [remove(a, first)]);
            assert_same(&session, &open_4_6(), &what);
        }
    }
}

#[test]
fn a_survey_the_player_made_stays() {
    let surveyed = after([survey(0, true)]);
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let mut before = surveyed.clone();
        apply(&mut before, [add(0, start), remove(0, start)]);
        assert_same(&before, &surveyed, start.1);

        let again = [survey(0, false), survey(0, true)];
        let mut since = after([add(0, start)]);
        apply(&mut since, again);
        apply(&mut since, [remove(0, start)]);
        assert_same(&since, &surveyed, start.1);

        let since = after([add(0, start), survey(OTHER_EMPIRE, true), remove(0, start)]);
        let other = after([survey(OTHER_EMPIRE, true)]);
        let country = |session| entity_text(session, EntityKind::Country, OTHER_EMPIRE);
        assert_eq!(country(&since), country(&other), "{}", start.1);
    }
}

/// A survey of the whole system passes over the planet, which the add has surveyed.
#[test]
fn a_survey_of_the_system_keeps_the_planet_s() {
    let opened = open_4_6();
    let surveyed = after([survey_system(&opened, 0, true)]);
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let mut since = after([add(0, start)]);
        let system = survey_system(&since, 0, true);
        apply(&mut since, [system, remove(0, start)]);
        let country = |session| entity_text(session, EntityKind::Country, 0);
        assert_eq!(country(&since), country(&surveyed), "{}", start.1);
        let planet = planet_text(&since, PLANET);
        assert!(planet.contains("surveyed_by=0"), "{}: {planet}", start.1);

        // Its survey taken off with the system's, the removal finds none to take back.
        let mut off = after([add(0, start)]);
        let system = survey_system(&off, 0, false);
        apply(&mut off, [system, remove(0, start)]);
        assert_same(&off, &opened, start.1);
    }
}

/// `surveyed_by` passes only to an empire that still lists the planet.
#[test]
fn a_survey_passes_to_no_empire_that_lost_its_own() {
    for (first, second) in [(BAOL, JINXON), (ZRONI, ADAKKARIA), (JINXON, BAOL)] {
        let unsurvey = || survey(OTHER_EMPIRE, false);
        let mut session = after([add(0, first), add(OTHER_EMPIRE, second), unsurvey()]);
        apply(&mut session, [remove(0, first)]);
        assert!(!planet_text(&session, PLANET).contains("surveyed_by="));
        let alone = after([add(OTHER_EMPIRE, second), unsurvey()]);
        assert_same(&session, &alone, first.1);
    }
}

/// The removal names no planet, and the same site or anomaly stands on one before it.
#[test]
fn a_removal_takes_the_start_it_added_and_not_its_twin() {
    let survey_other = || Op::SetSurveyed {
        country: 0,
        body: OTHER_PLANET,
        surveyed: true,
    };
    for (start, twin) in [
        (BAOL, vec![baol_site(OTHER_PLANET)]),
        (JINXON, vec![survey_other(), jinxon_anomaly(OTHER_PLANET)]),
    ] {
        let alone = after(twin);
        let mut session = alone.clone();
        apply(&mut session, [add(0, start), remove(0, start)]);
        assert_same(&session, &alone, start.1);
    }
}

/// With the start's planet deleted, the removal takes the twin.
#[test]
fn a_removal_whose_planet_went_takes_the_twin() {
    let mut session = after([add(0, JINXON), Op::DeleteBody { body: PLANET }]);
    let survey_other = Op::SetSurveyed {
        country: 0,
        body: OTHER_PLANET,
        surveyed: true,
    };
    let twin = [
        survey_other,
        jinxon_anomaly(OTHER_PLANET),
        remove(0, JINXON),
    ];
    apply(&mut session, twin);
    assert!(!planet_text(&session, OTHER_PLANET).contains("anomaly="));
}

/// The marks of a deleted planet do not reach the one that takes its id, and undoing the
/// deletion brings them back.
#[test]
fn marks_go_with_their_planet() {
    let opened = open_4_6();
    let added_system = Op::AddSystemFromSpec { spec: beside() };
    let with_system = after([added_system.clone()]);
    let system = *with_system.graph().order.last().expect("a system");
    let in_system = planet_ids(&with_system, system)[1];
    let Op::AddBody { spec, at, .. } = meissa_v() else {
        unreachable!("it adds a planet");
    };
    let added_body = Op::AddBody {
        system: SYSTEM,
        spec,
        at,
    };
    let result = opened.clone().apply(added_body.clone()).expect("a planet");
    let body = result.created.planets[0];
    let cases = [
        (&added_body, body, Op::DeleteBody { body }),
        (&added_system, in_system, Op::RemoveSystem { system }),
        (&added_system, in_system, Op::DeleteSystem { system }),
    ];
    for (addition, body, deletion) in cases {
        let what = format!("{deletion:?}");
        let twin = || [baol_site(body), add_to(body, 0, JINXON), remove(0, JINXON)];
        let mut fresh = after([addition.clone()]);
        let alone = fresh.clone();
        apply(&mut fresh, twin());

        let mut again = after([addition.clone(), add_to(body, 0, BAOL)]);
        apply(&mut again, [deletion, addition.clone()]);
        apply(&mut again, twin());
        let planet = |session| planet_text(session, body);
        assert_eq!(planet(&again), planet(&fresh), "{what}");

        // Back to before the deletion.
        undo(&mut again, 5);
        apply(&mut again, [remove(0, BAOL)]);
        assert_same(&again, &alone, &what);
    }

    for deletion in [
        Op::DeleteBody { body: PLANET },
        Op::DeleteSystem { system: SYSTEM },
    ] {
        for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
            let mut session = after([add(0, start), deletion.clone()]);
            undo(&mut session, 1);
            apply(&mut session, [remove(0, start)]);
            assert_same(&session, &opened, start.1);
        }
    }
}

/// The Zroni site reads a country flag named for its planet, which must not reach the planet
/// that takes the id.
#[test]
fn a_country_flag_named_for_an_added_planet_goes_with_it() {
    let opened = after([Op::AddSystemFromSpec { spec: beside() }]);
    let system = *opened.graph().order.last().expect("a system");
    let body = planet_ids(&opened, system)[1];
    let flag = format!("zroni_arc_chain_{body}=");
    for deletion in [Op::DeleteBody { body }, Op::RemoveSystem { system }] {
        let mut session = opened.clone();
        apply(&mut session, [add_to(body, 0, ZRONI)]);
        assert!(text(&session).contains(&flag));
        let what = format!("{deletion:?}");
        consistent_step(&mut session, &what, deletion);
        assert!(!text(&session).contains(&flag), "{what}");
        assert!(text(&session).contains("zroni_intro="), "{what}");
    }
}

/// The spike's system, moved to stand beside [`SYSTEM`] and linked to it.
fn beside() -> SystemSpec {
    SystemSpec {
        x: 50.0,
        y: 200.0,
        lanes: vec![SYSTEM],
        ..mura()
    }
}

/// An entry another empire's list held before the add is not the add's to take.
#[test]
fn another_empire_s_anomaly_entry_stays() {
    for start in [JINXON, ADAKKARIA] {
        let mut session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
            insert_after(
                gamestate,
                &["\ncountry=", "\n\t1=\n\t{", "\t\tevents=\n\t\t{"],
                &format!("\n\t\t\tanomalies=\n\t\t\t{{\n\t\t\t\t{PLANET} \n\t\t\t}}"),
            );
        });
        let opened = session.clone();
        apply(&mut session, [add(0, start), remove(0, start)]);
        assert_same(&session, &opened, start.1);
    }
}

/// Nobody can tell whether the intro or an earlier survey marked the planet of a start the
/// file holds.
#[test]
fn a_start_the_file_held_leaves_its_marks() {
    let mut left = String::new();
    let opened = text(&open_4_6());
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let mut held = reopened(&mut after([add(0, start)]));
        apply(&mut held, [remove(0, start)]);
        let diff = line_diff(&opened, &text(&held), ("never held", "removed"));
        left += &format!("{}\n{diff}\n", start.1);
    }
    common::snapshot("a_removal_leaves", &left);
}
