//! Opening a backup as a copy with no file: what it opens as, where it can be saved, and that
//! the backup is only read.
use std::path::{Path, PathBuf};

use sgf_core::backup::{self, BackupCause};
use sgf_core::document::{self, Document};
use sgf_core::ops::Op;
use sgf_core::session::{DiskChange, Session};

use crate::common::fixture::GRAMMAR;
use crate::common::{contents, holds, open_copy};

fn move_a_system(session: &mut Session, x: f64) {
    // System 2 is in the sample save and in the scenario.
    let (system, y) = (2, 60.0);
    session.apply(Op::MoveSystem { system, x, y }).unwrap();
}

/// Save `session`, just opened, over its own file; the backup of the file as it was opened.
fn save_over(session: &mut Session) -> PathBuf {
    move_a_system(session, -150.0);
    session.save_to(None).expect("save").backup.expect("backup")
}

fn copy_of(path: &Path, backup: &Path) -> Session {
    Session::open_copy(path, backup).expect("open a copy")
}

#[test]
fn a_copy_is_clean_until_it_is_edited_and_becomes_a_file_of_its_own_once_saved() {
    let save = tempfile::tempdir().unwrap();
    let scenario = tempfile::tempdir().unwrap();
    for (dir, (mut session, path)) in [
        (&save, open_copy(save.path())),
        (&scenario, GRAMMAR.open_copy(scenario.path())),
    ] {
        let backup = save_over(&mut session);
        let held = Document::load(&backup).expect("the backup");
        let before = contents(dir.path());

        let mut copy = copy_of(&path, &backup);

        assert_eq!(copy.path(), None);
        assert!(holds(&copy, held.original()));
        assert!(!copy.is_dirty(), "nothing to lose yet");
        assert_eq!(copy.disk_change(), DiskChange::Unchanged);
        let opened = copy.open_result().expect("what opening it reports");
        assert_eq!((opened.path, opened.cloud), (None, false));

        move_a_system(&mut copy, -120.0);
        assert!(copy.is_dirty());
        copy.undo().expect("undo");
        assert!(!copy.is_dirty(), "back to the backup's version");
        copy.redo().expect("redo");
        assert!(matches!(copy.save_to(None), Err(document::Error::NoPath)));
        assert_eq!(contents(dir.path()), before);

        let to = dir.path().join("restored.file");
        let saved = copy.save_as(&to).expect("save as");

        assert_eq!(saved.backup, None);
        assert_eq!(copy.path(), Some(to.as_path()));
        assert!(!copy.is_dirty());
        let mut after = contents(dir.path());
        assert!(after.remove("restored.file").is_some());
        assert_eq!(after, before, "the file and its backup stand");

        move_a_system(&mut copy, -110.0);
        copy.save_to(None).expect("save in place");
        assert_eq!(backup::list(&to, None).len(), 1);
        assert_eq!(backup::list(&path, None).len(), 1);
    }
}

#[test]
fn a_copy_is_never_written_over_a_backup_kept_or_not() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let backup = save_over(&mut session);
    let kept = dir
        .path()
        .join("scenario_grammar.txt.bak-20200101-000000-kept");
    std::fs::copy(&backup, &kept).unwrap();
    let new = dir.path().join("new.txt.bak-20200101-000000-2-kept");
    let mut copy = copy_of(&path, &backup);
    move_a_system(&mut copy, -120.0);
    let before = contents(dir.path());

    for to in [&backup, &kept, &new] {
        for refused in [copy.save_as(to), copy.save_copy_with(to, |_| {})] {
            assert!(
                matches!(&refused, Err(document::Error::BackupName { path }) if path == to),
                "{refused:?}"
            );
        }
    }
    assert_eq!(contents(dir.path()), before);
    assert!(copy.is_dirty(), "the edit is still open");
}

#[test]
fn a_file_saved_over_from_a_copy_says_which_backup_it_came_from() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let backup = save_over(&mut session);
    let from = Some(backup.file_name().unwrap().to_str().unwrap().to_owned());
    let mut copy = copy_of(&path, &backup);
    move_a_system(&mut copy, -120.0);

    let beside = copy.save_copy_with(dir.path().join("copy.txt"), |_| {});
    let over = copy.save_as(&path).expect("save over the file");

    for saved in [beside.expect("a copy beside it"), over] {
        assert_eq!(saved.cause, BackupCause::SaveAs { from: from.clone() });
        assert_eq!(saved.changes.len(), 1);
    }
    assert!(backup.exists());
    assert_eq!(backup::list(&path, None).len(), 2);
}

#[test]
fn a_backup_renamed_since_it_was_listed_is_found_under_its_other_name() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let loose = save_over(&mut session);
    let kept = backup::keep(&loose, true).expect("keep");

    assert!(holds(&copy_of(&path, &loose), &GRAMMAR.bytes()));
    let restored = backup::restore(&path, &loose, |_| {}).expect("restore");
    assert!(restored.written);
    assert_eq!(std::fs::read(&path).unwrap(), GRAMMAR.bytes());
    assert!(kept.exists() && !loose.exists());

    backup::keep(&kept, false).expect("let go");
    assert!(holds(&copy_of(&path, &kept), &GRAMMAR.bytes()));

    std::fs::remove_file(&loose).unwrap();
    for gone in [&loose, &kept] {
        for refused in [
            Session::open_copy(&path, gone).map(drop),
            backup::restore(&path, gone, |_| {}).map(drop),
        ] {
            assert!(
                matches!(&refused, Err(document::Error::Io { path, .. }) if path == gone),
                "{refused:?}"
            );
        }
    }
}

#[test]
fn a_renamed_backup_that_cannot_be_read_is_not_said_to_be_gone() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let loose = save_over(&mut session);
    let kept = backup::keep(&loose, true).expect("keep");
    // A folder is there and never reads as a file, on any platform.
    std::fs::remove_file(&kept).unwrap();
    std::fs::create_dir(&kept).unwrap();

    let refused = Session::open_copy(&path, &loose);

    assert!(
        matches!(&refused, Err(document::Error::Io { path, source })
            if *path == kept && source.kind() != std::io::ErrorKind::NotFound),
        "{:?}",
        refused.err()
    );
}

#[test]
fn a_backup_of_a_file_that_is_gone_opens_and_a_damaged_one_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let backup = save_over(&mut session);
    std::fs::remove_file(&path).unwrap();
    assert!(!copy_of(&path, &backup).is_dirty());

    let other = dir.path().join("other.sav");
    let refused = Session::open_copy(&other, &backup);
    assert!(
        matches!(refused, Err(document::Error::NotABackup { .. })),
        "{:?}",
        refused.err()
    );
    let whole = std::fs::read(&backup).unwrap();
    std::fs::write(&backup, &whole[..whole.len() / 2]).unwrap();
    let refused = Session::open_copy(&path, &backup);
    assert!(
        matches!(&refused, Err(document::Error::BackupUnreadable { path, .. }) if *path == backup),
        "{:?}",
        refused.err()
    );
}
