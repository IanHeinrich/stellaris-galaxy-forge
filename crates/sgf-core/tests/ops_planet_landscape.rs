//! The landscape op on the 4.5 sample: the diff each change produces is snapshotted, the
//! planet page reads the landscape back, and undo puts the original bytes back.

use sgf_core::entity::get_planet_page;
use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common;
use common::edit::{open_4_5_edited, planet_text, replace_once};
use common::examples::{ADDED_BODY, meissa_v, sol_habitat};
use common::{current, open_3_4, open_4_5};

const JUNK: &str = "pc_junkheap";

/// Ruinous Core, a Ratlings junk world: `pc_nuked` with the junk heap's landscape.
const RUINOUS_CORE: u32 = 4913;

fn set(body: u32, landscape: Option<&str>) -> Op {
    Op::SetBodyLandscape {
        body,
        landscape: landscape.map(str::to_owned),
    }
}

/// Body `id`'s landscape, as its page reads it from the session's bytes.
fn landscape(session: &Session, id: u32) -> Option<String> {
    let page = get_planet_page(session.doc(), id).unwrap_or_else(|e| panic!("planet {id}: {e}"));
    page.landscape
}

/// Snapshot `to` on `body`, and check the page reads it, and that undo puts the original bytes
/// and landscape back and redo the new one.
fn change(body: u32, to: Option<&str>, snapshot: &str) {
    let mut session = open_4_5();
    let step = common::field_step(&mut session, snapshot, set(body, to), |s| {
        landscape(s, body)
    });
    assert_eq!(step.after.as_deref(), to, "{snapshot}");
    assert!(!step.result.reclassifies);
}

#[test]
fn an_uncolonised_planet_is_given_a_landscape_after_its_size() {
    change(585, Some(JUNK), "landscape_set_4_5");
}

/// The capital: the game wrote the line in the same place on a colonised planet.
#[test]
fn a_colony_is_given_a_landscape_after_its_size() {
    change(2, Some("pc_gaia"), "landscape_colony_4_5");
}

#[test]
fn a_landscape_is_replaced_in_place() {
    change(RUINOUS_CORE, Some("pc_gaia"), "landscape_replace_4_5");
}

#[test]
fn a_landscape_is_taken_off() {
    change(RUINOUS_CORE, None, "landscape_clear_4_5");
}

/// Stellaris 3.14 writes the line after `entity_name`, so one that stands there is
/// rewritten there.
#[test]
fn a_landscape_written_after_the_model_is_replaced_where_it_stands() {
    let held = "\t\t\tentity=2\n\t\t\tentity_name=\"some_entity\"\n\t\t\tpicture=\"pc_old\"\n";
    let mut session = open_4_5_edited(|gamestate| {
        let at = gamestate.find("\n\t\t585=\n").expect("planet 585");
        let mut rest = gamestate.split_off(at);
        let end = rest.find("\t\t\tentity=2\n").expect("its entity") + "\t\t\tentity=2\n".len();
        let mut planet: String = rest.drain(..end).collect();
        replace_once(&mut planet, "\t\t\tentity=2\n", held);
        gamestate.push_str(&planet);
        gamestate.push_str(&rest);
    });
    session.apply(set(585, Some(JUNK))).expect("a landscape");
    let text = planet_text(&session, 585);
    assert!(text.contains(&held.replace("pc_old", JUNK)), "{text}");
    assert_eq!(text.matches("picture=").count(), 1);
}

/// The install says which landscapes have art and the core does not, so a key is written as
/// given; a star takes one, and so does a save from before 4.0.
#[test]
fn any_key_any_body_and_any_version_takes_a_landscape() {
    let mut session = open_4_5();
    session
        .apply(set(585, Some("pc_not_in_install")))
        .expect("a key with no art");
    assert_eq!(
        landscape(&session, 585).as_deref(),
        Some("pc_not_in_install")
    );
    let star = session.apply(set(584, Some(JUNK))).expect("a star");
    assert_eq!(
        star.entry.description.to_string(),
        "Gave star Xu Nur #584 the landscape pc_junkheap"
    );

    let mut old = open_3_4();
    let before = current(&old);
    old.apply(set(2, Some(JUNK))).expect("a 3.4 save's planet");
    let text = planet_text(&old, 2);
    let size = text.find("\t\t\tplanet_size=").expect("its size");
    let next = text[size..].lines().nth(1).expect("the line after");
    assert_eq!(next, "\t\t\tpicture=\"pc_junkheap\"");
    old.undo().expect("undo").expect("something to undo");
    assert_eq!(current(&old), before);
}

#[test]
fn an_added_planet_taken_out_comes_back_with_its_landscape() {
    let mut session = open_4_5();
    session.apply(meissa_v()).expect("add Meissa V");
    session
        .apply(set(ADDED_BODY, Some(JUNK)))
        .expect("a landscape");
    let given = current(&session);
    session
        .apply(Op::DeleteBody { body: ADDED_BODY })
        .expect("take it out");
    session.undo().expect("undo").expect("something to undo");
    assert_eq!(current(&session), given);
}

#[test]
fn an_added_habitat_taken_out_comes_back_with_its_landscape() {
    let mut session = open_4_5();
    let added = session.apply(sol_habitat()).expect("add a habitat");
    let habitat = added.created.planets[0];
    session
        .apply(set(habitat, Some(JUNK)))
        .expect("a landscape");
    let given = current(&session);
    session
        .apply(Op::DeleteBody { body: habitat })
        .expect("take it out");
    session.undo().expect("undo").expect("something to undo");
    assert_eq!(current(&session), given);
}

#[test]
fn a_landscape_is_refused_for_no_change_an_unknown_planet_or_text_that_breaks_the_file() {
    let mut session = open_4_5();
    let refusals = [
        (set(99_999, Some(JUNK)), "Planet #99999 doesn't exist."),
        (
            set(RUINOUS_CORE, Some(JUNK)),
            "The landscape of Ruinous Core #4913 is already pc_junkheap.",
        ),
        (
            set(585, None),
            "Can't take the landscape off Xu Nur I #585, because it has none of its own.",
        ),
        (
            set(585, Some("pc_junk\"heap")),
            "Can't use \"pc_junk\\\"heap\" as a landscape. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
        ),
        (set(585, Some("")), "Nothing was entered for a landscape."),
    ];
    common::assert_refusals(&mut session, refusals);
}
