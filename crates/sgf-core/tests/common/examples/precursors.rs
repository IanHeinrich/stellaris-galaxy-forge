//! The Vultaum start the precursor examples add and take out, and the session they take it
//! out of.
use std::sync::{LazyLock, Mutex};

use sgf_core::ops::{Op, PrecursorMarks, PrecursorStart};
use sgf_core::session::Session;

use super::held;

/// The Vultaum start as the base game's intro, `precursor.1`, leaves it: the S6 spike's
/// in-game diff, written out by hand so no test reads the install.
fn vultaum_start() -> PrecursorStart {
    PrecursorStart {
        country_flags: vec!["vultaum_intro".to_owned()],
        global_flags: Vec::new(),
        event_chains: vec!["vultaum_chain".to_owned()],
        progress_flags: (1..=3).map(|n| format!("vultaum_{n}")).collect(),
    }
}

/// What shows an empire has a precursor, for the five classic ones: their intro flags, the
/// Lost Makers choices, and a progress flag of the Vultaum and of the Irassian chains.
pub fn classic_marks() -> PrecursorMarks {
    let names = ["vultaum", "yuht", "first_league", "irassian", "cybrex"];
    PrecursorMarks {
        country_flags: names
            .iter()
            .map(|name| format!("{name}_intro"))
            .chain((1..=5).map(|n| format!("lost_makers_precursor_{n}_selected")))
            .chain(["vultaum_2".to_owned(), "irassians_1".to_owned()])
            .collect(),
        event_chains: names.iter().map(|name| format!("{name}_chain")).collect(),
    }
}

/// [`vultaum_start`] for country 0 of the 4.6 sample, which has no precursor yet.
pub fn add_vultaum() -> Op {
    Op::AddPrecursor {
        country: 0,
        precursor: "precursor_1".to_owned(),
        name: Some("Vultaum".to_owned()),
        body: None,
        start: vultaum_start(),
        held: classic_marks(),
        restore: None,
    }
}

/// [`add_vultaum`] taken out again.
pub fn remove_vultaum() -> Op {
    Op::RemovePrecursor {
        country: 0,
        precursor: "precursor_1".to_owned(),
        name: Some("Vultaum".to_owned()),
        body: None,
        start: vultaum_start(),
        held: classic_marks(),
    }
}

/// The 4.6 sample with [`add_vultaum`] applied.
pub fn save_4_6_with_added_precursor() -> Session {
    static ADDED: LazyLock<Mutex<Session>> = LazyLock::new(|| {
        let mut session = super::super::open_4_6();
        session.apply(add_vultaum()).expect("add the Vultaum");
        Mutex::new(session)
    });
    held(&ADDED).clone()
}
