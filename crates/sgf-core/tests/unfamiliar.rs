//! Telling a save in a shape the editor doesn't know from one the game wrote.

use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::views::Capabilities;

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
        "4.4-early.sav",
        "4.5-day-one.sav",
        "4.6-day-one.sav",
        "4.5-late.sav",
        "4.6-late.sav",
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
fn a_path_is_missed_only_in_the_versions_that_write_it() {
    for (sample, key, said) in [
        (SAMPLE_4_5, "\t\tzones=", "no districts has zones"),
        (SAMPLE_4_6, "\t\tzone_slots=", "no districts has zone_slots"),
    ] {
        assert_eq!(renamed(sample, key, "\t\tparts=").unfamiliar(), [said]);
    }
}

#[test]
fn the_links_of_a_colony_and_a_queue_are_missed() {
    for (key, said) in [
        ("\n\t\tdistricts=", "no colony has districts"),
        ("\n\t\tpop_jobs=", "no colony has pop_jobs"),
    ] {
        assert_eq!(
            renamed(SAMPLE_4_6, key, "\n\t\tparts=").unfamiliar(),
            [said]
        );
    }
    let queue = "\n\t\t\t\tlocation=";
    assert_eq!(
        renamed(SAMPLE_4_6, queue, "\n\t\t\t\tplace=").unfamiliar(),
        [
            "no construction.queue_mgr.queues has location.id",
            "no construction.queue_mgr.queues has location.type",
        ]
    );
}

#[test]
fn the_version_is_read_from_the_meta_when_the_gamestate_has_none() {
    let edited = |gamestate_version: &str, meta_version: &str, zones: &str| {
        open_edited_sample(SAMPLE_4_5, |gamestate, meta| {
            let version = "version=\"Cygnus v4.5.0\"";
            assert!(gamestate.contains(version) && meta.contains(version));
            *gamestate = gamestate.replacen(version, gamestate_version, 1);
            *gamestate = gamestate.replace("\t\tzones=", zones);
            *meta = meta.replacen(version, meta_version, 1);
        })
        .unfamiliar()
    };
    let (unread, read) = ("version=\"Cygnus\"", "version=\"Cygnus v4.5.0\"");
    assert_eq!(edited(unread, read, "\t\tzones="), [""; 0]);
    assert_eq!(
        edited(unread, read, "\t\tparts="),
        ["no districts has zones"]
    );
    assert_eq!(
        edited(unread, unread, "\t\tzones="),
        ["the version could not be read"]
    );
}

/// A table that came with a later version is not missed besides.
#[test]
fn a_save_from_before_4_0_is_told_of_for_what_its_pages_leave_out() {
    let old = Session::open(SAMPLE_3_4).expect("open");
    assert!(old.doc().index().section("colony").is_none());
    assert_eq!(
        old.unfamiliar(),
        ["it is from before 4.0: its colonies, moons, rings and military fleets are not read"]
    );
    let shows_colonies = |session: &Session| Capabilities::of(session.doc()).colonies;
    assert!(!shows_colonies(&old));
    assert!(shows_colonies(&common::open()));
    assert!(shows_colonies(&common::open_4_6()));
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
