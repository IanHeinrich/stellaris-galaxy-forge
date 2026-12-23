//! Telling a save in a shape the editor doesn't know from one the game wrote.

use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common;
use common::{SAMPLE_3_4, SAMPLE_4_5, SAMPLE_4_6, open_edited_sample};

/// The sample at `path` with each `from` in its gamestate written `to`.
fn renamed(path: &str, from: &str, to: &str) -> Session {
    open_edited_sample(path, |gamestate, _| {
        assert!(gamestate.contains(from), "{path} holds {from}");
        *gamestate = gamestate.replace(from, to);
    })
}

#[test]
fn a_save_the_game_wrote_is_known_and_so_is_a_scenario() {
    for name in [
        "3.4.sav",
        "4.4-early.sav",
        "4.5-day-one.sav",
        "4.6-day-one.sav",
        "issues.sav",
        "paint_a_galaxy.txt",
        "4.4-early.scenario.txt",
    ] {
        let path = format!("{}/../../testdata/{name}", env!("CARGO_MANIFEST_DIR"));
        let session = Session::open(path).expect(name);
        assert_eq!(session.unfamiliar(), [""; 0], "{name}");
    }
}

#[test]
fn a_renamed_key_or_table_is_told_of_whether_or_not_a_link_shows_it() {
    for (from, to, said) in [
        ("hyperlane=", "lane=", "no galactic_object has hyperlane"),
        ("star_class=", "class=", "no galactic_object has star_class"),
        (
            "\nstarbase_mgr=",
            "\nstations=",
            "no starbase_mgr.starbases",
        ),
        ("carrier=", "holder=", "no colony has carrier.type"),
        (
            "fleets_manager=",
            "fleets=",
            "no country has fleets_manager.owned_fleets",
        ),
    ] {
        let lines = renamed(SAMPLE_4_6, from, to).unfamiliar();
        assert!(lines.iter().any(|line| line == said), "{from}: {lines:?}");
        assert!(
            !lines.iter().any(|line| line.contains("links")),
            "{from}: {lines:?}"
        );
    }
    for sample in [SAMPLE_4_5, SAMPLE_4_6] {
        let lines = renamed(sample, "deposit_holder=", "on=").unfamiliar();
        assert!(
            lines
                .iter()
                .any(|line| line.contains(" links disagree, the first: ")),
            "{lines:?}"
        );
    }
}

#[test]
fn a_table_that_came_with_a_later_version_is_not_missed() {
    let session = Session::open(SAMPLE_3_4).expect("open");
    assert!(session.doc().index().section("colony").is_none());
    assert_eq!(session.unfamiliar(), [""; 0]);
}

/// The sectors are empty in a game that starts with nobody but a nomad.
#[test]
fn an_empty_table_is_not_a_missing_one() {
    let session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        let at = gamestate.find("\nsectors=").expect("the sectors") + 1;
        let end = at + gamestate[at..].find("\n}").expect("their end") + 2;
        gamestate.replace_range(at..end, "sectors=\n{\n}");
    });
    let lines = session.unfamiliar();
    assert!(
        !lines.iter().any(|line| line.contains("sectors")),
        "{lines:?}"
    );
}

#[test]
fn an_edit_changes_nothing_of_what_the_file_was_as_opened() {
    let mut session = renamed(SAMPLE_4_6, "star_class=", "class=");
    let before = session.unfamiliar();
    session
        .apply(Op::MoveSystem {
            system: 1,
            x: 20.0,
            y: 30.0,
        })
        .expect("an unfamiliar save is still edited");
    assert_eq!(session.unfamiliar(), before);
}
