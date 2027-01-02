//! Writing a save over the player's file: the backup it keeps, and the file it leaves
//! when the write fails.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use sgf_core::archive::{self, Place, RawSave};
use sgf_core::document::{self, Document};
use sgf_core::message::Message;
use sgf_core::ops::{FlagHolder, Op};
use sgf_core::session::{SaveConsent, Session};

use crate::common::damage::spoil;
use crate::common::references::{BROKEN, MISMATCH, entity, patch};
use crate::common::{SAMPLE, SAMPLE_4_5, SAMPLE_4_6, files_in, load_4_5, open_copy};
use crate::ops_move_fleet::{ARMADA, go};

fn only(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

const MOVE: Op = Op::MoveSystem {
    system: 0,
    x: -150.0,
    y: 60.0,
};

#[test]
fn an_edited_save_keeps_the_original_as_its_backup_and_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let original = std::fs::read(&path).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    session.apply(MOVE).unwrap();

    let outcome = session.save_to(None).expect("save in place");

    let backup = outcome.backup.expect("a backup of the original");
    assert_eq!(std::fs::read(&backup).unwrap(), original);
    let backup_modified = std::fs::metadata(&backup).unwrap().modified().unwrap();
    assert_eq!(
        backup_modified, modified,
        "the backup keeps the original's time"
    );
    let reopened = Session::open(&path).expect("reopen the saved file");
    let zero = &reopened.graph().systems[&0];
    assert_eq!((zero.x, zero.y), (-150.0, 60.0));
    let backup_name = backup.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(
        files_in(dir.path(), ""),
        only(&["4.4-early.sav", &backup_name]),
        "no temp file is left"
    );
}

#[test]
fn a_save_its_check_refuses_leaves_the_file_on_disk_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("4.4-early.sav");
    std::fs::copy(SAMPLE, &path).unwrap();
    let original = std::fs::read(&path).unwrap();
    let RawSave { gamestate, meta } = archive::read_sav(&path).unwrap();
    let mut checked = None;

    let refused = archive::write_sav_with(
        &Place::new(&path).unwrap(),
        [b"edited=yes\n".as_slice(), &gamestate].into_iter(),
        &meta,
        |written, written_meta| {
            checked = Some((written.len(), written_meta == meta));
            Err(Message::text("refused"))
        },
        |_| {},
    );

    assert!(
        matches!(&refused, Err(archive::Error::Unverified { path: p, .. }) if *p == path),
        "{refused:?}"
    );
    assert_eq!(
        checked,
        Some((gamestate.len() + 11, true)),
        "the check saw both members as written"
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(
        files_in(dir.path(), ""),
        only(&["4.4-early.sav"]),
        "no backup and no temp file"
    );
}

#[cfg(windows)]
#[test]
#[allow(clippy::permissions_set_readonly_false)]
fn a_read_only_save_is_left_as_it_was_when_the_save_fails() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let original = std::fs::read(&path).unwrap();
    let mut permissions = std::fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&path, permissions.clone()).unwrap();
    session.apply(MOVE).unwrap();

    let refused = session.save_to(None);

    let left = files_in(dir.path(), "");
    permissions.set_readonly(false);
    std::fs::set_permissions(&path, permissions).unwrap();
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(left, only(&["4.4-early.sav"]), "no backup and no temp file");
}

const MOVE_AGAIN: Op = Op::MoveSystem {
    system: 0,
    x: -140.0,
    y: 60.0,
};

/// A copy of the 4.5 sample in `dir` as an editor bug would leave it: opened, one system
/// moved, and `broken` patched into its bytes.
fn open_broken(dir: &Path, broken: impl FnOnce(&mut Document)) -> (Session, PathBuf) {
    let path = dir.join("4.5-day-one.sav");
    std::fs::copy(SAMPLE_4_5, &path).unwrap();
    let mut doc = Document::load(&path).expect("open the copy");
    broken(&mut doc);
    let mut session = Session::from_document(Some(path.clone()), doc).expect("a session");
    session.apply(MOVE).unwrap();
    (session, path)
}

const AGREED: SaveConsent = SaveConsent {
    force: false,
    mismatches: true,
};

/// Mining station fleet 362 loses its only ship, which the game crashes on.
fn lose_a_ship(doc: &mut Document) {
    let ship = entity(doc, "ships", None, 2044);
    doc.replace(ship, b"2044=none".to_vec()).expect("replace");
}

/// Two systems list starbase 35, which the game played on with.
fn list_a_starbase_twice(doc: &mut Document) {
    let system = entity(doc, "galactic_object", None, 9);
    patch(doc, system, "\t\t\t4294967295 \n", "\t\t\t35 \n");
}

#[test]
fn a_save_an_edit_broke_replaces_nothing_whatever_is_agreed_to() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_broken(dir.path(), |doc| {
        lose_a_ship(doc);
        list_a_starbase_twice(doc);
    });
    let original = std::fs::read(&path).unwrap();

    for consent in [SaveConsent::default(), AGREED] {
        let refused = session.save_to_with(None, consent, |_| {});

        let Err(document::Error::LinksBroken { path: at, findings }) = refused else {
            panic!("{refused:?}");
        };
        assert_eq!(at, path);
        let codes: Vec<_> = findings.iter().map(|f| f.code).collect();
        assert_eq!(codes, [BROKEN, MISMATCH]);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert_eq!(
            files_in(dir.path(), ""),
            only(&["4.5-day-one.sav"]),
            "no backup and no temp file"
        );
        assert!(session.is_dirty(), "the edits are still open");
    }
}

#[test]
fn a_save_an_edit_left_disagreeing_replaces_nothing_until_it_is_agreed_to() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_broken(dir.path(), list_a_starbase_twice);
    let original = std::fs::read(&path).unwrap();

    let asked = session.save_to(None);

    let Err(document::Error::LinksDisagree { findings, .. }) = asked else {
        panic!("{asked:?}");
    };
    assert_eq!(findings.len(), 1);
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(files_in(dir.path(), ""), only(&["4.5-day-one.sav"]));

    let saved = session.save_to_with(None, AGREED, |_| {}).expect("agreed");
    assert_eq!(saved.findings, findings);
    let backup = saved.backup.expect("a backup of the original");
    assert_eq!(std::fs::read(&backup).unwrap(), original);

    session.apply(MOVE_AGAIN).unwrap();
    session
        .save_to(None)
        .expect("what was agreed to is not asked about again");
}

#[test]
fn a_copy_takes_the_broken_document_and_leaves_the_session_on_its_own_file() {
    let dir = tempfile::tempdir().unwrap();
    let (session, path) = open_broken(dir.path(), lose_a_ship);
    let original = std::fs::read(&path).unwrap();

    let own = session.save_copy_with(&path, |_| {});
    assert!(
        matches!(own, Err(document::Error::CopyOverOriginal { .. })),
        "{own:?}"
    );
    let copy = dir.path().join("copy.sav");
    let outcome = session.save_copy_with(&copy, |_| {}).expect("a copy");

    assert_eq!(outcome.path, copy);
    let written = archive::read_sav(&copy).expect("the copy reads").gamestate;
    assert!(written == session.doc().pieces().collect::<Vec<_>>().concat());
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(
        files_in(dir.path(), ""),
        only(&["4.5-day-one.sav", "copy.sav"])
    );
    assert_eq!(session.path(), Some(path.as_path()));
    assert!(session.is_dirty(), "the edits are still unsaved");
}

#[cfg(windows)]
#[test]
fn a_copy_over_the_sessions_own_file_is_refused_when_that_file_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let (session, path) = open_broken(dir.path(), lose_a_ship);
    std::fs::remove_file(&path).unwrap();

    let own = session.save_copy_with(dir.path().join("4.5-DAY-ONE.SAV"), |_| {});

    assert!(
        matches!(own, Err(document::Error::CopyOverOriginal { .. })),
        "{own:?}"
    );
    assert_eq!(files_in(dir.path(), ""), only(&[]));
}

#[test]
fn a_fault_the_file_was_opened_with_saves_without_a_word() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.sav");
    let mut doc = Document::load(SAMPLE_4_5).expect("the sample");
    lose_a_ship(&mut doc);
    list_a_starbase_twice(&mut doc);
    doc.save_as(&path).expect("write the broken save");
    let mut session = Session::open(&path).expect("open the broken save");
    session.apply(MOVE).unwrap();

    session.save_to(None).expect("save in place");
}

/// One row of any table that can't be read leaves the check of everything else as it was.
#[test]
fn a_broken_link_holds_the_save_back_whatever_row_cant_be_read() {
    const SHIP_GONE: &str =
        "fleet 362 has no ship left. It names ships 2044, which the save does not hold.";
    let rows = [
        ("galactic_object", 9),
        ("planets", 1),
        ("deposit", 18),
        ("fleet", 0),
        ("ships", 0),
        ("starbase_mgr", 0),
        ("colony", 0),
        ("megastructures", 1),
        ("bypasses", 1),
        ("natural_wormholes", 0),
        ("ambient_object", 0),
        ("sectors", 0),
        ("country", 0),
        ("leaders", 285_212_672),
        ("army", 0),
    ];
    for (table, id) in rows {
        let sample = load_4_5();
        let mut gamestate = String::from_utf8(sample.original().to_vec()).expect("utf-8");
        spoil(&mut gamestate, table, id);
        let mut doc = Document::from_bytes(gamestate.into_bytes(), sample.meta().to_vec())
            .expect("index the save");
        lose_a_ship(&mut doc);
        let mut session = Session::from_document(None, doc).expect("a session");
        let flag = Op::AddFlag {
            holder: FlagHolder::Galaxy,
            name: "sgf_example_flag".to_owned(),
        };
        session.apply(flag).expect("an edit");
        let dir = tempfile::tempdir().unwrap();
        let refused = session.save_as(dir.path().join("copy.sav"));
        let Err(document::Error::LinksBroken { findings, .. }) = refused else {
            panic!("{table} {id}: {refused:?}");
        };
        let found: Vec<String> = findings.iter().map(|i| i.message.to_string()).collect();
        assert_eq!(found, [SHIP_GONE], "{table} {id}");
    }
}

/// Deleting a system leaves its nebula naming it, and a new wormhole pair is in neither
/// system's `bypasses`: the game copes with the one and fills in the other.
#[test]
fn a_link_an_op_leaves_to_the_game_saves_without_a_word() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("4.6-day-one.sav");
    std::fs::copy(SAMPLE_4_6, &path).unwrap();
    let mut session = Session::open(&path).expect("open the copy");
    let members: Vec<u32> = session
        .graph()
        .nebulae
        .iter()
        .flat_map(|nebula| nebula.systems.clone())
        .collect();
    let deleted = members
        .into_iter()
        .find(|&system| session.apply(Op::DeleteSystem { system }).is_ok());
    assert!(deleted.is_some(), "a nebula's system is deleted");
    let mut systems: Vec<u32> = session.graph().systems.keys().copied().collect();
    systems.sort_unstable();
    let paired = systems.windows(2).find(|ends| {
        let (a, b) = (ends[0], ends[1]);
        let pair = Op::AddWormholePair { a, b, at: None };
        session.apply(pair).is_ok()
    });
    assert!(paired.is_some(), "a pair of systems takes a wormhole");

    session.save_to(None).expect("save in place");
}

/// A mining station moved away, its new system deleted under it, an armada deleted and the
/// date moved.
#[test]
fn fleet_and_date_edits_save_without_a_word() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("4.6-day-one.sav");
    std::fs::copy(SAMPLE_4_6, &path).unwrap();
    let mut session = Session::open(&path).expect("open the copy");
    for op in [
        go(299, 12, (40.0, 0.0), None),
        Op::DeleteSystem { system: 12 },
        Op::DeleteFleet { fleet: ARMADA },
        Op::SetDate {
            date: "2300.01.01".parse().expect("a date"),
        },
    ] {
        session.apply(op).expect("an edit");
        session.save_to(None).expect("save in place");
    }
}
