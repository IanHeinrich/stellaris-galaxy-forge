//! `AddPrecursor` and `RemovePrecursor` on the sample saves, with the Vultaum start written
//! out as the install's intro leaves it: the diff the add writes, what the projections read
//! back, undo and the inverse, and each refusal.

use sgf_core::ops::{FlagHolder, Op, PrecursorStart};
use sgf_core::session::Session;

use crate::common;
use common::diff::{consistent_step, round_trip, snapshot_step};
use common::edit::{insert_after, open_4_5_edited};
use common::examples::precursors::{add_vultaum, remove_vultaum, save_4_6_with_added_precursor};
use common::{assert_refusals, country, current, open, open_4_6, reopened};

/// The names of country `id`'s flags as the projections read them.
fn flag_names(session: &Session, id: u32) -> Vec<String> {
    country(&session.graph().countries, id)
        .flags
        .iter()
        .map(|flag| flag.name.clone())
        .collect()
}

fn yuht() -> PrecursorStart {
    PrecursorStart {
        country_flags: vec!["yuht_intro".to_owned()],
        event_chains: vec!["yuht_chain".to_owned()],
        ..PrecursorStart::default()
    }
}

/// An add of `start` for precursor `precursor` to country 0.
fn other(start: PrecursorStart, precursor: &str) -> Op {
    Op::AddPrecursor {
        country: 0,
        precursor: precursor.to_owned(),
        name: None,
        body: None,
        start,
        restore: None,
    }
}

/// The 4.4 sample's country 0, whose Cybrex intro has fired and gone no further.
fn cybrex(add: bool) -> Op {
    let start = PrecursorStart {
        country_flags: vec!["cybrex_intro".to_owned()],
        event_chains: vec!["cybrex_chain".to_owned()],
        progress_flags: vec!["cybrex_1".to_owned()],
        ..PrecursorStart::default()
    };
    let precursor = "precursor_5".to_owned();
    match add {
        true => Op::AddPrecursor {
            country: 0,
            precursor,
            name: None,
            body: None,
            start,
            restore: None,
        },
        false => Op::RemovePrecursor {
            country: 0,
            precursor,
            name: None,
            body: None,
            start,
            marked: None,
        },
    }
}

#[test]
fn the_vultaum_start_is_written_as_the_intro_leaves_it_and_read_back() {
    let mut session = open_4_6();
    assert!(!flag_names(&session, 0).contains(&"vultaum_intro".to_owned()));
    let result = snapshot_step(&mut session, "add_vultaum_4_6", add_vultaum());
    assert_eq!(
        result.entry.description.to_string(),
        "Added the Vultaum precursor to Red Giant Empire #0"
    );
    assert_eq!(result.inverse, remove_vultaum());
    assert!(flag_names(&session, 0).contains(&"vultaum_intro".to_owned()));
    assert!(flag_names(&reopened(&mut session), 0).contains(&"vultaum_intro".to_owned()));
}

#[test]
fn each_op_undoes_to_the_bytes_and_galaxy_it_started_from() {
    round_trip(open_4_6(), add_vultaum());
    let mut added = save_4_6_with_added_precursor();
    consistent_step(&mut added, "remove_vultaum", remove_vultaum());
}

#[test]
fn the_inverse_of_each_puts_the_bytes_back() {
    let mut session = open_4_6();
    let opened = current(&session);
    let added = session.apply(add_vultaum()).expect("add");
    let with = current(&session);
    let removed = session.apply(added.inverse).expect("remove");
    assert_eq!(current(&session), opened);
    session.apply(removed.inverse).expect("add again");
    assert_eq!(current(&session), with);
}

#[test]
fn a_start_the_save_holds_is_taken_out_and_written_back() {
    let mut session = open();
    let opened = current(&session);
    let result = snapshot_step(&mut session, "remove_cybrex_4_4", cybrex(false));
    assert!(!flag_names(&session, 0).contains(&"cybrex_intro".to_owned()));
    assert_eq!(
        result.entry.description.to_string(),
        "Removed the precursor_5 precursor from empire #0"
    );
    session.apply(result.inverse).expect("add it again");
    assert_eq!(
        current(&session),
        opened,
        "the start comes back as the game wrote it"
    );
}

#[test]
fn the_precursor_it_holds_a_body_and_a_galaxy_without_the_region_are_refused() {
    let mut session = save_4_6_with_added_precursor();
    let with_body = match add_vultaum() {
        Op::AddPrecursor {
            country,
            precursor,
            name,
            start,
            restore,
            ..
        } => Op::AddPrecursor {
            country,
            precursor,
            name,
            body: Some(7),
            start,
            restore,
        },
        _ => unreachable!("an add"),
    };
    assert_refusals(
        &mut session,
        [
            (
                add_vultaum(),
                "precursor precursor_1 is already Red Giant Empire #0's: it holds the flag vultaum_intro",
            ),
            (
                with_body,
                "precursor_1's intro places nothing on a planet, so it takes no planet",
            ),
        ],
    );
    let mut fresh = open_4_6();
    assert_refusals(
        &mut fresh,
        [
            (
                other(yuht(), "precursor_nowhere"),
                "no system of the galaxy carries precursor_nowhere, so its precursor has no region here",
            ),
            (
                remove_vultaum(),
                "precursor precursor_1 is not Red Giant Empire #0's",
            ),
        ],
    );
}

#[test]
fn a_second_precursor_is_given_beside_the_first_and_each_is_taken_out_alone() {
    let mut session = save_4_6_with_added_precursor();
    let opened = current(&session);
    let added = session
        .apply(other(yuht(), "precursor_2"))
        .expect("a second precursor");
    assert_eq!(
        added.entry.description.to_string(),
        "Added the precursor_2 precursor to Red Giant Empire #0"
    );
    let both = flag_names(&session, 0);
    assert!(both.contains(&"vultaum_intro".to_owned()) && both.contains(&"yuht_intro".to_owned()));
    let with_both = current(&session);
    session.undo().expect("undo").expect("an op");
    assert_eq!(current(&session), opened);
    session.redo().expect("redo").expect("an op");
    assert_eq!(current(&session), with_both);

    session.apply(remove_vultaum()).expect("take the first out");
    let left = flag_names(&session, 0);
    assert!(!left.contains(&"vultaum_intro".to_owned()));
    assert!(left.contains(&"yuht_intro".to_owned()), "the second stays");
    assert!(
        String::from_utf8(current(&session))
            .expect("text")
            .contains("event_chain=\"yuht_chain\""),
        "the second's chain stays"
    );
    session.undo().expect("undo").expect("an op");
    assert_eq!(current(&session), with_both);
}

#[test]
fn an_empire_with_another_precursor_an_origin_s_choice_or_a_progress_flag_is_given_one_more() {
    let mut cybrex_empire = open();
    cybrex_empire
        .apply(other(yuht(), "precursor_2"))
        .expect("beside the Cybrex");
    for flag in ["lost_makers_precursor_2_selected", "irassians_1"] {
        let mut session = open_4_6();
        session
            .apply(Op::AddFlag {
                holder: FlagHolder::Country { country: 0 },
                name: flag.to_owned(),
                value: None,
            })
            .expect("the flag");
        session.apply(add_vultaum()).expect(flag);
    }
}

#[test]
fn a_chain_that_has_gone_on_is_not_taken_out() {
    let mut flagged = save_4_6_with_added_precursor();
    flagged
        .apply(Op::AddFlag {
            holder: FlagHolder::Country { country: 0 },
            name: "vultaum_2".to_owned(),
            value: None,
        })
        .expect("the first artifact's flag");
    assert_refusals(
        &mut flagged,
        [(
            remove_vultaum(),
            "Red Giant Empire #0's precursor chain has gone on (it holds the flag vultaum_2), so its precursor stays",
        )],
    );

    let events = ["\ncountry=", "\t\tevents=\n\t\t{"];
    let mut counted = open_4_5_edited(|text| {
        insert_after(
            text,
            &events,
            "\n\t\t\tevent_chain=\n\t\t\t{\n\t\t\t\tevent_chain=\"vultaum_chain\"\n\t\t\t\tcounter=\n\t\t\t\t{\n\t\t\t\t\tvultaum_artifacts=2\n\t\t\t\t}\n\t\t\t}",
        );
    });
    let mut completed = open_4_5_edited(|text| {
        insert_after(
            text,
            &events,
            "\n\t\t\tcompleted_event_chain=\"vultaum_chain\"",
        );
    });
    assert_refusals(
        &mut counted,
        [(
            remove_vultaum(),
            &*progressed("vultaum_chain's counter vultaum_artifacts is above 0"),
        )],
    );
    assert_refusals(
        &mut completed,
        [(remove_vultaum(), &*progressed("vultaum_chain is completed"))],
    );
}

/// The refusal of a removal from the 4.5 sample's country 0 whose chain has gone on as
/// `how` says.
fn progressed(how: &str) -> String {
    format!("Test Empire #0's precursor chain has gone on ({how}), so its precursor stays")
}

#[test]
fn a_chain_is_begun_inside_an_events_block_written_on_one_line() {
    let mut session = open_4_5_edited(|text| {
        replace_first_after(
            text,
            "\ncountry=",
            "\t\tevents=\n\t\t{\n\t\t}",
            "\t\tevents={ }",
        );
    });
    let opened = current(&session);
    session
        .apply(other(yuht(), "precursor_2"))
        .expect("begin the chain");
    let text = String::from_utf8(current(&session)).expect("text");
    let at = text.find("event_chain=\"yuht_chain\"").expect("the record");
    let before = &text[..at];
    assert!(
        before.ends_with("\t\tevents=\n\t\t{\n\t\t\tevent_chain=\n\t\t\t{\n\t\t\t\t"),
        "{}",
        &before[before.len() - 60..]
    );
    session.undo().expect("undo").expect("an op");
    assert_eq!(current(&session), opened);
}

/// `from` made `to` at its first place after `anchor` in `text`.
#[track_caller]
fn replace_first_after(text: &mut String, anchor: &str, from: &str, to: &str) {
    let start = text.find(anchor).expect("the anchor");
    let at = start + text[start..].find(from).expect("the text to replace");
    text.replace_range(at..at + from.len(), to);
}
