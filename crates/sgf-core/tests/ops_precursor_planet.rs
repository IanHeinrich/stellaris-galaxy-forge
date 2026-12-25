//! `AddPrecursor` and `RemovePrecursor` for the precursors whose intro places something on the
//! planet surveyed, on the 4.6 sample, with the Baol, Zroni, Jinxon and adAkkaria starts
//! written out as the S6 spike's in-game diffs show them: the diff the add writes, undo and
//! the inverse, the planet a removal finds, a Lost Makers origin's choice, and each refusal.

use sgf_core::ops::{BinaryFlagsBefore, FlagHolder, Op, PrecursorMarked};
use sgf_core::session::Session;

use crate::common;
use common::diff::{round_trip, snapshot_step, unified_diff};
use common::edit::{insert_after, planet_text, system_text};
use common::examples::precursors::{
    adakkaria_start, add_on, baol_start, jinxon_start, remove_on, zroni_start,
};
use common::{SAMPLE_4_6, assert_refusals, current, open_4_6, open_edited_sample};

/// A barren planet of the 4.6 sample with no flags, site, anomaly, `binary_flags` or
/// `surveyed_by`, and the system it stands in.
const PLANET: u32 = 62;
/// A planet of the 4.6 sample holding a dig site, and one holding an anomaly.
const WITH_SITE: u32 = 566;
const WITH_ANOMALY: u32 = 496;

fn baol(body: Option<u32>) -> Op {
    add_on(0, "precursor_baol_1", "Baol", baol_start(), body)
}

fn zroni(body: Option<u32>) -> Op {
    add_on(0, "precursor_zroni_1", "Zroni", zroni_start(), body)
}

fn jinxon(body: Option<u32>) -> Op {
    add_on(0, "precursor_inetian", "Jinxon", jinxon_start(), body)
}

fn remove_baol(body: Option<u32>, marked: Option<PrecursorMarked>) -> Op {
    remove_on(0, "precursor_baol_1", "Baol", baol_start(), body, marked)
}

fn remove_jinxon(body: Option<u32>, marked: Option<PrecursorMarked>) -> Op {
    remove_on(
        0,
        "precursor_inetian",
        "Jinxon",
        jinxon_start(),
        body,
        marked,
    )
}

/// The system planet [`PLANET`] stands in: the `origin` of its `coordinate`.
fn planet_system(session: &Session) -> u32 {
    let text = planet_text(session, PLANET);
    let at = text.find("origin=").expect("the planet's origin") + "origin=".len();
    let digits: String = text[at..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().expect("a system id")
}

#[test]
fn the_baol_start_places_its_dig_site_and_star_flag_as_the_intro_does() {
    let mut session = open_4_6();
    let system = planet_system(&session);
    let result = snapshot_step(&mut session, "add_baol_4_6", baol(Some(PLANET)));
    assert!(
        result
            .entry
            .description
            .to_string()
            .starts_with("Added the Baol precursor to Red Giant Empire #0, on "),
        "{}",
        result.entry.description
    );
    let marked = PrecursorMarked {
        surveyed: true,
        survey_listed: true,
        ..PrecursorMarked::default()
    };
    assert_eq!(result.inverse, remove_baol(Some(PLANET), Some(marked)));
    assert!(system_text(&session, system).contains("first_grunur_site0="));
    let planet = planet_text(&session, PLANET);
    assert!(
        planet.contains("surveyed_by=0"),
        "the game shows a site once surveyed"
    );
    let text = String::from_utf8(current(&session)).expect("text");
    assert!(text.contains("\t\t\ttype=\"grunur_digsite_1\"\n"));
    assert!(text.contains(&format!("\t\t\t\tid={PLANET}\n")));
}

#[test]
fn the_jinxon_start_places_its_anomaly_found_and_surveyed_by_the_empire() {
    let mut session = open_4_6();
    let result = snapshot_step(&mut session, "add_jinxon_4_6", jinxon(Some(PLANET)));
    let marked = PrecursorMarked {
        surveyed: true,
        listed: true,
        survey_listed: true,
        prevent_anomaly: None,
    };
    assert_eq!(result.inverse, remove_jinxon(Some(PLANET), Some(marked)));
    let planet = planet_text(&session, PLANET);
    assert!(
        planet.contains("anomaly=\"STORMS_PREC_WM_ONE\""),
        "{planet}"
    );
    assert!(planet.contains("surveyed_by=0"), "{planet}");
    assert!(
        !planet.contains("precursor_world"),
        "the game runs no on_spawn"
    );
}

#[test]
fn the_zroni_start_adds_its_deposit_prevent_anomaly_and_a_flag_named_by_the_planet() {
    let mut session = open_4_6();
    let system = planet_system(&session);
    let result = snapshot_step(&mut session, "add_zroni_4_6", zroni(Some(PLANET)));
    let Op::RemovePrecursor { marked, .. } = result.inverse else {
        panic!("a removal")
    };
    assert_eq!(
        marked.and_then(|marked| marked.prevent_anomaly),
        Some(BinaryFlagsBefore::Absent)
    );
    let planet = planet_text(&session, PLANET);
    assert!(planet.contains("binary_flags=72"), "{planet}");
    let text = String::from_utf8(current(&session)).expect("text");
    assert!(text.contains("type=\"d_zro_deposit_2\""));
    assert!(text.contains("type=\"zroni_digsite_1\""));
    assert!(text.contains(&format!("zroni_arc_chain_{PLANET}=")));
    assert!(system_text(&session, system).contains("first_zroni_site0="));
}

/// A removal the player asks for leaves the survey the add marked: the planet may have had it.
#[test]
fn each_start_undoes_and_its_removal_leaves_the_survey_it_marked() {
    let mut left = String::new();
    for (name, add, remove) in [
        ("Baol", baol(Some(PLANET)), remove_baol(Some(PLANET), None)),
        (
            "Zroni",
            zroni(Some(PLANET)),
            remove_on(
                0,
                "precursor_zroni_1",
                "Zroni",
                zroni_start(),
                Some(PLANET),
                None,
            ),
        ),
        (
            "Jinxon",
            jinxon(Some(PLANET)),
            remove_jinxon(Some(PLANET), None),
        ),
    ] {
        round_trip(open_4_6(), add.clone());
        let mut session = open_4_6();
        session.apply(add).expect("add");
        session.apply(remove).expect("remove");
        left += &format!("{name}\n{}\n", unified_diff(&session, None));
    }
    common::snapshot("a_removal_leaves", &left);
}

#[test]
fn a_removal_without_a_planet_finds_it_and_leaves_what_it_cannot_tell_the_add_set() {
    let mut session = open_4_6();
    session.apply(jinxon(Some(PLANET))).expect("add Jinxon");
    let result = session.apply(remove_jinxon(None, None)).expect("remove");
    let planet = planet_text(&session, PLANET);
    assert!(!planet.contains("anomaly="), "{planet}");
    assert!(planet.contains("surveyed_by=0"), "{planet}");
    let Op::AddPrecursor { body, restore, .. } = result.inverse else {
        panic!("an add")
    };
    assert_eq!(body, Some(PLANET));
    assert_eq!(
        restore.map(|restore| restore.country_flags.len()),
        Some(1),
        "the intro flag goes back where it stood"
    );

    let mut baol_session = open_4_6();
    baol_session.apply(baol(Some(PLANET))).expect("add Baol");
    baol_session
        .apply(remove_baol(None, None))
        .expect("remove from the planet holding the site");
    let text = String::from_utf8(current(&baol_session)).expect("text");
    assert!(!text.contains("grunur_digsite_1"), "the site is taken");
    let planet = planet_text(&baol_session, PLANET);
    assert!(planet.contains("surveyed_by=0"), "{planet}");
}

#[test]
fn a_start_that_places_something_needs_a_planet_free_of_a_site_or_anomaly() {
    let mut session = open_4_6();
    assert_refusals(
        &mut session,
        [
            (
                baol(None),
                "precursor_baol_1's intro places its start on a planet, so it needs one",
            ),
            (
                baol(Some(WITH_SITE)),
                &*format!("planet {WITH_SITE} already has dig site 0"),
            ),
            (
                jinxon(Some(WITH_ANOMALY)),
                &*format!("planet {WITH_ANOMALY} already has anomaly DISTAR_LIVING_CAT"),
            ),
        ],
    );
}

#[test]
fn a_precursor_kept_to_one_empire_is_refused_once_the_galaxy_has_given_it() {
    let mut session = open_4_6();
    session.apply(baol(Some(PLANET))).expect("add Baol");
    assert_refusals(
        &mut session,
        [(
            add_on(1, "precursor_baol_1", "Baol", baol_start(), Some(PLANET)),
            "the Baol precursor is already Red Giant Empire #0's, and only one empire of a galaxy can have it",
        )],
    );

    let mut flagged = open_4_6();
    flagged
        .apply(Op::AddFlag {
            holder: FlagHolder::Galaxy,
            name: "baol_started".to_owned(),
            value: None,
        })
        .expect("the global flag");
    assert_refusals(
        &mut flagged,
        [(
            baol(Some(PLANET)),
            "the Baol precursor is already taken, and only one empire of a galaxy can have it",
        )],
    );
}

/// The 4.6 sample's country 0 holding `baol_intro` and a Grunur site on [`PLANET`] whose
/// entry holds `site`, its `events` holding `events`: a Baol start the game wrote.
fn baol_held(site: &str, events: &str) -> Session {
    open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        insert_after(
            gamestate,
            &["\ncountry=", "\t\tflags=\n\t\t{"],
            "\n\t\t\tbaol_intro=62808000",
        );
        insert_after(gamestate, &["\ncountry=", "\t\tevents=\n\t\t{"], events);
        insert_after(
            gamestate,
            &["\narchaeological_sites=", "\tsites=\n\t{"],
            &format!(
                "\n\t\t9=\n\t\t{{\n\t\t\tlocation=\n\t\t\t{{\n\t\t\t\ttype=2\n\t\t\t\tid={PLANET}\n\t\t\t}}{site}\n\t\t\ttype=\"grunur_digsite_1\"\n\t\t\tdays_left=90\n\t\t\tdifficulty=2\n\t\t}}"
            ),
        );
    })
}

/// The refusal of a removal from the 4.6 sample's country 0 whose start has gone on as
/// `how` says.
fn progressed(how: &str) -> String {
    format!("Red Giant Empire #0's precursor chain has gone on ({how}), so its precursor stays")
}

#[test]
fn a_start_whose_site_or_anomaly_has_gone_on_is_not_taken_out() {
    let mut session = open_4_6();
    session.apply(jinxon(Some(PLANET))).expect("add Jinxon");
    session
        .apply(Op::RemoveAnomaly { body: PLANET })
        .expect("research it");
    let error = session
        .apply(remove_jinxon(Some(PLANET), None))
        .expect_err("progressed")
        .to_string();
    assert!(
        error.contains("(the anomaly STORMS_PREC_WM_ONE on "),
        "{error}"
    );
    assert!(
        error.ends_with(" is gone), so its precursor stays"),
        "{error}"
    );
    assert_refusals(
        &mut session,
        [(
            remove_jinxon(None, None),
            &*progressed("the anomaly STORMS_PREC_WM_ONE is gone"),
        )],
    );

    let fresh = "\n\t\t\tlast_excavator_country=4294967295\n\t\t\texcavator_fleet=4294967295\n\t\t\tindex=0\n\t\t\tclues=0\n\t\t\tlast_roll=0";
    let dug = "\n\t\t\tlast_excavator_country=0\n\t\t\texcavator_fleet=4294967295\n\t\t\tindex=0\n\t\t\tclues=2\n\t\t\tlast_roll=4";
    let error = baol_held(dug, "")
        .apply(remove_baol(None, None))
        .expect_err("dug")
        .to_string();
    assert!(
        error.contains("(the dig site grunur_digsite_1 on "),
        "{error}"
    );
    assert!(error.contains(" has been dug)"), "{error}");
    let mut begun = baol_held(fresh, "\n\t\t\tcompleted_event_chain=\"baol_chain\"");
    assert_refusals(
        &mut begun,
        [(
            remove_baol(None, None),
            &*progressed("baol_chain has begun"),
        )],
    );
    baol_held(fresh, "")
        .apply(remove_baol(None, None))
        .expect("a start the game wrote, untouched, is taken out");
}

#[test]
fn the_adakkaria_start_places_its_anomaly_as_jinxon_does() {
    let add = add_on(
        0,
        "precursor_adakkaria",
        "adAkkaria",
        adakkaria_start(),
        Some(PLANET),
    );
    round_trip(open_4_6(), add.clone());
    let mut session = open_4_6();
    let result = session.apply(add).expect("add adAkkaria");
    assert!(
        result
            .entry
            .description
            .to_string()
            .starts_with("Added the adAkkaria precursor to Red Giant Empire #0, on "),
        "{}",
        result.entry.description
    );
    let planet = planet_text(&session, PLANET);
    assert!(planet.contains("anomaly=\"STORMS_PREC_ONE\""), "{planet}");
    assert!(planet.contains("surveyed_by=0"), "{planet}");
    let text = String::from_utf8(current(&session)).expect("text");
    assert!(text.contains("\tadakkaria_started="));
    assert!(text.contains("\t\t\tadakkaria_intro="));
}

/// The 4.6 sample with `edit` applied to its gamestate.
fn edited(edit: impl FnOnce(&mut String)) -> Session {
    open_edited_sample(SAMPLE_4_6, |gamestate, _| edit(gamestate))
}

#[test]
fn an_add_puts_back_the_anomaly_list_and_binary_flags_the_planet_had() {
    let mut listed = edited(|text| {
        insert_after(
            text,
            &["\ncountry=", "\t\tevents=\n\t\t{"],
            &format!("\n\t\t\tanomalies=\n\t\t\t{{\n\t\t\t\t{PLANET} \n\t\t\t}}"),
        );
    });
    let opened = current(&listed);
    let added = listed.apply(jinxon(Some(PLANET))).expect("add Jinxon");
    let Op::RemovePrecursor { marked, .. } = &added.inverse else {
        panic!("a removal")
    };
    assert_eq!(marked.map(|marked| marked.listed), Some(false));
    listed.undo().expect("undo").expect("the add");
    assert_eq!(
        current(&listed),
        opened,
        "the empire still lists the planet"
    );

    let mut flagged = edited(|text| {
        insert_after(
            text,
            &[
                "\nplanets=",
                &format!("\n\t\t{PLANET}=\n\t\t{{"),
                "\n\t\t\t}",
            ],
            "\n\t\t\tbinary_flags=64",
        );
    });
    let opened = current(&flagged);
    let added = flagged.apply(zroni(Some(PLANET))).expect("add Zroni");
    assert!(planet_text(&flagged, PLANET).contains("binary_flags=72"));
    let Op::RemovePrecursor { marked, .. } = &added.inverse else {
        panic!("a removal")
    };
    assert_eq!(
        marked.and_then(|marked| marked.prevent_anomaly),
        Some(BinaryFlagsBefore::Held { value: 64 })
    );
    flagged.undo().expect("undo").expect("the add");
    assert!(planet_text(&flagged, PLANET).contains("binary_flags=64"));
    assert_eq!(current(&flagged), opened);
}

#[test]
fn a_planet_another_empire_surveyed_is_listed_as_surveyed_by_the_receiver_too() {
    let mut session = edited(|text| {
        insert_after(
            text,
            &[
                "\nplanets=",
                &format!("\n\t\t{PLANET}=\n\t\t{{"),
                "\n\t\t\t}",
            ],
            "\n\t\t\tsurveyed_by=1",
        );
    });
    let opened = current(&session);
    let entry = format!("\t\t\t{{\n\t\t\t\ttype=0\n\t\t\t\tid={PLANET}\n\t\t\t}}\n \n");
    assert!(!String::from_utf8_lossy(&opened).contains(&entry));
    let added = session.apply(baol(Some(PLANET))).expect("add Baol");
    let Op::RemovePrecursor { marked, .. } = &added.inverse else {
        panic!("a removal")
    };
    let expected = PrecursorMarked {
        survey_listed: true,
        ..PrecursorMarked::default()
    };
    assert_eq!(*marked, Some(expected));
    let text = String::from_utf8(current(&session)).expect("text");
    let country = text.find("\ncountry=").expect("the countries");
    let listed = text[country..].find(&entry).map(|at| at + country);
    let next = text[country..].find("\n\t1=\n").map(|at| at + country);
    assert!(
        listed.is_some_and(|at| next.is_none_or(|next| at < next)),
        "empire 0 lists it"
    );
    assert!(planet_text(&session, PLANET).contains("surveyed_by=1"));
    session.undo().expect("undo").expect("an edit");
    assert_eq!(current(&session), opened);
}

/// The 4.6 sample as a Lost Makers origin leaves it when country `country` chose
/// `precursor`: the choice on the country and the precursor's global flag set.
fn chosen_by(country: u32, chosen: &str, started: &str) -> Session {
    let mut session = open_4_6();
    for (holder, name) in [
        (FlagHolder::Country { country }, chosen),
        (FlagHolder::Galaxy, started),
    ] {
        session
            .apply(Op::AddFlag {
                holder,
                name: name.to_owned(),
                value: None,
            })
            .expect("the origin's flag");
    }
    session
}

#[test]
fn the_empire_whose_origin_chose_a_precursor_can_be_given_it_and_one_more() {
    let baol_chosen = "lost_makers_precursor_baol_1_selected";
    let mut session = chosen_by(0, baol_chosen, "baol_started");
    let opened = current(&session);
    session
        .apply(baol(Some(PLANET)))
        .expect("the origin's choice");
    assert_eq!(
        String::from_utf8(current(&session))
            .expect("text")
            .matches("\tbaol_started=")
            .count(),
        1,
        "the origin's global flag is not written again"
    );
    session.undo().expect("undo").expect("an edit");
    assert_eq!(current(&session), opened);

    session.redo().expect("redo").expect("the add");
    session
        .apply(remove_baol(Some(PLANET), None))
        .expect("remove it");
    let removed = String::from_utf8(current(&session)).expect("text");
    assert_eq!(
        removed.matches("\tbaol_started=").count(),
        1,
        "the origin's global flag stays"
    );
    assert!(!removed.contains("\tbaol_intro="));

    let mut others = chosen_by(0, baol_chosen, "baol_started");
    assert_refusals(
        &mut others,
        [(
            add_on(1, "precursor_baol_1", "Baol", baol_start(), Some(PLANET)),
            "the Baol precursor is already reserved by Red Giant Empire #0, and only one empire of a galaxy can have it",
        )],
    );
    let opened = current(&others);
    others
        .apply(zroni(Some(PLANET)))
        .expect("one more beside the origin's choice");
    others.undo().expect("undo").expect("an op");
    assert_eq!(current(&others), opened);

    let mut both = chosen_by(1, baol_chosen, "baol_started");
    both.apply(Op::AddFlag {
        holder: FlagHolder::Country { country: 0 },
        name: "baol_intro".to_owned(),
        value: None,
    })
    .expect("an intro flag");
    let refused = both
        .apply(add_on(
            5,
            "precursor_baol_1",
            "Baol",
            baol_start(),
            Some(PLANET),
        ))
        .expect_err("taken")
        .to_string();
    assert!(
        refused.starts_with("the Baol precursor is already Red Giant Empire #0's"),
        "the empire given it is named before the one that chose it: {refused}"
    );
}
