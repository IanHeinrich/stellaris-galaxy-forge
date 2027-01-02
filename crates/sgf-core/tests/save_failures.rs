//! A save that cannot land, or that something else gets in the way of: what stands on disk
//! afterwards, what is still open, and what the player reads.
use std::path::Path;
use std::time::{Duration, SystemTime};

use sgf_core::ops::Op;
use sgf_core::session::{DiskChange, SaveConsent, Session};
use sgf_core::{backup, document, export};

use crate::common::fixture::GRAMMAR;
use crate::common::{files_in, open_copy};

fn moved(system: u32, x: f64) -> Op {
    Op::MoveSystem { system, x, y: 60.0 }
}

/// What every refused save leaves: the edit, open and unsaved.
fn assert_still_open(session: &Session) {
    assert!(session.is_dirty(), "the edit is unsaved");
    assert_eq!(session.history().undo.len(), 1, "and still open");
}

/// Writes `bytes` to `path` once, when a save's new file has been written and before it is put
/// in place.
fn meanwhile(path: &Path, bytes: &'static [u8]) -> impl FnMut(f64) {
    let mut left = Some(bytes);
    move |fraction| {
        if fraction >= 0.75
            && let Some(bytes) = left.take()
        {
            std::fs::write(path, bytes).expect("write from outside");
        }
    }
}

const NEWER: &[u8] = b"the game's newer bytes";

#[test]
fn a_file_written_over_during_a_save_is_asked_about_as_any_other() {
    let dir = tempfile::tempdir().unwrap();
    for (mut session, path, system) in [
        {
            let (session, path) = open_copy(dir.path());
            (session, path, 0)
        },
        {
            let (session, path) = GRAMMAR.open_copy(dir.path());
            (session, path, 2)
        },
    ] {
        session.apply(moved(system, -150.0)).unwrap();
        let before = files_in(dir.path(), "");

        let refused = session.save_to_with(None, SaveConsent::default(), meanwhile(&path, NEWER));

        assert!(
            matches!(&refused, Err(document::Error::ChangedOnDisk { path: p }) if *p == path),
            "{refused:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), NEWER);
        assert_eq!(files_in(dir.path(), ""), before, "no backup, no temp file");
        assert_still_open(&session);

        let overwrite = SaveConsent {
            force: true,
            mismatches: false,
        };
        let saved = session
            .save_to_with(None, overwrite, |_| {})
            .expect("the player agreed to write over it");
        assert_eq!(std::fs::read(saved.backup.unwrap()).unwrap(), NEWER);
        let reopened = Session::open(&path).expect("reopen");
        assert_eq!(reopened.graph().systems[&system].x, -150.0);
    }
}

#[test]
fn another_file_written_during_a_save_to_it_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    session.apply(moved(2, 12.5)).unwrap();
    let standing = dir.path().join("standing.txt");
    std::fs::write(&standing, b"an older scenario").unwrap();
    let absent = dir.path().join("absent.txt");

    for other in [&standing, &absent] {
        let refused = session.save_as_with(other, SaveConsent::default(), meanwhile(other, NEWER));

        let refused = refused.expect_err("something else wrote it");
        assert_eq!(
            refused.to_string(),
            format!(
                "{} was not saved because another program changed it at the same time. Your edits are still open.",
                other.display()
            )
        );
        assert_eq!(std::fs::read(other).unwrap(), NEWER);
        assert_eq!(session.path(), Some(path.as_path()));
        assert_still_open(&session);
    }
    assert_eq!(files_in(dir.path(), "").len(), 3, "no backup, no temp file");
}

#[test]
fn a_file_deleted_during_a_save_is_written_again() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    session.apply(moved(2, 12.5)).unwrap();

    let saved = session.save_to_with(None, SaveConsent::default(), |fraction| {
        if fraction == 0.75 {
            std::fs::remove_file(&path).expect("delete from outside");
        }
    });

    let saved = saved.expect("a file that is gone is no conflict");
    assert!(saved.written && saved.backup.is_none());
    assert_eq!(files_in(dir.path(), "").len(), 1, "no temp file is left");
    assert!(!session.is_dirty());
    let reopened = Session::open(&path).expect("reopen");
    assert_eq!(reopened.graph().systems[&2].x, 12.5);
}

#[test]
fn a_file_written_over_as_a_save_ends_is_asked_about_at_the_next() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    session.apply(moved(2, 12.5)).unwrap();
    let as_it_ends = |fraction: f64| {
        if fraction == 1.0 {
            std::fs::write(&path, NEWER).expect("write from outside");
        }
    };

    let saved = session.save_to_with(None, SaveConsent::default(), as_it_ends);

    let backup = saved.expect("save").backup.expect("a backup");
    assert_eq!(session.disk_change(), DiskChange::Changed);
    session.apply(moved(2, 13.5)).unwrap();
    let refused = session.save_to(None);
    assert!(
        matches!(&refused, Err(document::Error::ChangedOnDisk { .. })),
        "{refused:?}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), NEWER);

    session.restore(&backup, true, as_it_ends).expect("restore");
    assert_eq!(session.disk_change(), DiskChange::Changed);
}

#[test]
fn a_failure_speaks_of_open_edits_only_when_there_are_some() {
    let dir = tempfile::tempdir().unwrap();
    let nowhere = dir.path().join("gone").join("map.txt");
    let missing = |rest: &str| {
        format!(
            "{} was not saved because its folder is missing. {rest}",
            nowhere.display()
        )
    };
    let (mut session, path) = GRAMMAR.open_copy(dir.path());

    let exported = export::write_scenario(&nowhere, &GRAMMAR.bytes()).unwrap_err();
    assert_eq!(exported.to_string(), missing("Nothing was written to it."));
    let unedited = session.save_as(&nowhere).unwrap_err();
    assert_eq!(unedited.to_string(), missing("Nothing was written to it."));

    session.apply(moved(2, 12.5)).unwrap();
    let copied = session.save_copy_with(&nowhere, |_| {}).unwrap_err();
    assert_eq!(copied.to_string(), missing("Your edits are still open."));

    let backup = session.save_to(None).unwrap().backup.expect("a backup");
    let changed = |rest: &str| {
        format!(
            "{} was not saved because another program changed it at the same time. {rest}",
            path.display()
        )
    };
    let restored = backup::restore(&path, &backup, meanwhile(&path, NEWER)).unwrap_err();
    assert_eq!(restored.to_string(), changed("Nothing was written to it."));
    assert_eq!(std::fs::read(&path).unwrap(), NEWER);
}

#[test]
fn a_save_into_a_missing_folder_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("campaign");
    std::fs::create_dir(&folder).unwrap();
    let (mut session, path) = GRAMMAR.open_copy(&folder);
    session.apply(moved(2, 12.5)).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();

    let refused = session.save_to(None).expect_err("there is no folder");

    assert_eq!(
        refused.to_string(),
        format!(
            "{} was not saved because its folder is missing. Your edits are still open.",
            path.display()
        )
    );
    assert_still_open(&session);
    std::fs::create_dir(&folder).unwrap();
    session.save_to(None).expect("save once the folder is back");
}

/// `name` in `dir`, last written `age` ago.
fn aged(dir: &Path, name: &str, age: Duration) {
    let file = std::fs::File::create(dir.join(name)).unwrap();
    file.set_modified(SystemTime::now() - age).unwrap();
}

const HOUR: Duration = Duration::from_secs(60 * 60);

#[test]
fn only_our_own_temp_files_over_a_day_old_are_cleared() {
    let ours = ".galaxy-forge-tmp-Ab12Cd";
    let not_ours = [
        ".tmpAb12Cd",
        "galaxy-forge-tmp-Ab12Cd",
        ".galaxy-forge-tmp-",
        ".galaxy-forge-tmp-Ab12Cd.sav",
        ".galaxy-forge-tmp-my save",
        "old.sav",
        "old.sav.bak-20200101-000000",
    ];
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    for name in not_ours {
        aged(dir.path(), name, 24 * 365 * HOUR);
    }
    aged(dir.path(), ".galaxy-forge-tmp-recent", 23 * HOUR);
    aged(dir.path(), ".galaxy-forge-tmp-Recent", 23 * HOUR);
    std::fs::create_dir(dir.path().join(".galaxy-forge-tmp-Folder")).unwrap();
    aged(elsewhere.path(), ours, 25 * HOUR);
    let kept = files_in(dir.path(), "");

    aged(dir.path(), ours, 25 * HOUR);
    Session::open(&path).expect("open");
    assert_eq!(files_in(dir.path(), ""), kept, "cleared on opening");

    aged(dir.path(), ours, 25 * HOUR);
    session.apply(moved(2, 12.5)).unwrap();
    let mut during = Vec::new();
    let saved = session
        .save_to_with(None, SaveConsent::default(), |_| {
            during.push(files_in(dir.path(), ".galaxy-forge-tmp-"));
        })
        .expect("save");
    std::fs::remove_file(saved.backup.expect("a backup")).unwrap();
    assert_eq!(files_in(dir.path(), ""), kept, "cleared on saving");
    let temps = files_in(dir.path(), ".galaxy-forge-tmp-").len();
    assert_eq!(during[0].len(), temps + 1, "the file being written is one");
    assert_eq!(files_in(elsewhere.path(), "").len(), 1);
}

#[cfg(windows)]
mod windows {
    use std::fs::{File, OpenOptions};
    use std::io::Write;
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use std::thread;
    use std::time::Instant;

    use super::*;
    use crate::common::contents;

    const STANDS: &str = "Your file is as it was and your edits are still open.";
    const SHARE_READ: u32 = 1;
    const SHARE_ALL: u32 = 7;
    const TEMPORARY: u32 = 0x100;

    fn hold(path: &Path, share: u32) -> File {
        let mut options = OpenOptions::new();
        options.read(true).share_mode(share);
        options.open(path).expect("hold the file")
    }

    #[test]
    fn a_save_lands_under_a_program_that_shares_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, path) = open_copy(dir.path());
        let original = std::fs::read(&path).unwrap();
        session.apply(moved(0, -150.0)).unwrap();

        let held = hold(&path, SHARE_ALL);
        let saved = session.save_to(None);
        drop(held);

        let backup = saved.expect("save").backup.expect("a backup");
        assert_eq!(std::fs::read(backup).unwrap(), original);
        let reopened = Session::open(&path).expect("reopen");
        assert_eq!(reopened.graph().systems[&0].x, -150.0);
        assert_eq!(files_in(dir.path(), "").len(), 2, "no temp file is left");
        let attributes = std::fs::metadata(&path).unwrap().file_attributes();
        assert_eq!(attributes & TEMPORARY, 0, "the save is no temporary file");
    }

    #[test]
    fn a_save_waits_for_a_program_that_soon_lets_the_file_go() {
        for share in [0, SHARE_READ] {
            let dir = tempfile::tempdir().unwrap();
            let (mut session, path) = GRAMMAR.open_copy(dir.path());
            session.apply(moved(2, 12.5)).unwrap();
            let held = hold(&path, share);
            let letting_go = thread::spawn(move || {
                thread::sleep(Duration::from_millis(600));
                drop(held);
            });

            let saved = session.save_to(None);

            letting_go.join().unwrap();
            let backup = saved.expect("save").backup.expect("a backup");
            assert_eq!(std::fs::read(backup).unwrap(), GRAMMAR.bytes());
            assert_eq!(files_in(dir.path(), "").len(), 2);
        }
    }

    #[test]
    fn a_save_under_a_program_that_keeps_the_file_changes_nothing() {
        for share in [0, SHARE_READ] {
            let dir = tempfile::tempdir().unwrap();
            let (mut session, path) = GRAMMAR.open_copy(dir.path());
            session.apply(moved(2, 12.5)).unwrap();
            let before = contents(dir.path());

            let held = hold(&path, share);
            let started = Instant::now();
            let refused = session.save_to(None);
            let waited = started.elapsed();
            drop(held);

            let refused = refused.expect_err("the file is held");
            assert!(waited >= Duration::from_secs(2), "gave up after {waited:?}");
            assert_eq!(
                refused.to_string(),
                format!(
                    "{} was not saved because another program is using it. {STANDS}",
                    path.display()
                )
            );
            assert_eq!(contents(dir.path()), before);
            assert_still_open(&session);
            session.save_to(None).expect("save once it is let go");
        }
    }

    #[test]
    fn a_save_waits_for_a_program_that_soon_unlocks_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, path) = GRAMMAR.open_copy(dir.path());
        session.apply(moved(2, 12.5)).unwrap();
        let held = hold(&path, SHARE_ALL);
        held.lock().expect("lock the file");
        let letting_go = thread::spawn(move || {
            thread::sleep(Duration::from_millis(600));
            drop(held);
        });

        let saved = session.save_to(None);

        letting_go.join().unwrap();
        let backup = saved.expect("save").backup.expect("a backup");
        assert_eq!(std::fs::read(backup).unwrap(), GRAMMAR.bytes());
        assert_eq!(files_in(dir.path(), "").len(), 2);
    }

    #[test]
    fn a_new_file_that_cannot_be_read_back_is_no_failed_check() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, path) = GRAMMAR.open_copy(dir.path());
        session.apply(moved(2, 12.5)).unwrap();
        let mut held = None;

        let refused = session.save_to_with(None, SaveConsent::default(), |fraction| {
            if fraction == 0.75 {
                let temp = files_in(dir.path(), ".galaxy-forge-tmp-");
                let temp = dir.path().join(temp.first().expect("the new file"));
                let locked = hold(&temp, SHARE_ALL);
                locked.lock().expect("lock the new file");
                held = Some(locked);
            }
        });
        drop(held);

        assert_eq!(
            refused.expect_err("the new file is locked").to_string(),
            format!(
                "{} was not saved because another program, such as a virus scanner, is using the new file. {STANDS}",
                path.display()
            )
        );
        assert_still_open(&session);
        session.save_to(None).expect("save once it is unlocked");
    }

    #[test]
    fn a_file_changed_by_the_program_that_holds_it_is_asked_about() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, path) = GRAMMAR.open_copy(dir.path());
        session.apply(moved(2, 12.5)).unwrap();
        let mut options = OpenOptions::new();
        let mut held = options.write(true).share_mode(0).open(&path).unwrap();
        let writing = thread::spawn(move || {
            thread::sleep(Duration::from_secs(1));
            held.write_all(NEWER).unwrap();
            held.set_len(NEWER.len() as u64).unwrap();
            thread::sleep(Duration::from_secs(3));
        });

        let refused = session.save_to(None);
        writing.join().unwrap();

        assert!(
            matches!(&refused, Err(document::Error::ChangedOnDisk { .. })),
            "{refused:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), NEWER);
        assert_eq!(files_in(dir.path(), "").len(), 1);
        assert_still_open(&session);
    }

    /// Clears the read-only flag when this drops, a failed test included.
    struct ReadOnly<'p>(&'p Path);

    impl<'p> ReadOnly<'p> {
        fn new(path: &'p Path) -> Self {
            set_read_only(path, true);
            Self(path)
        }
    }

    impl Drop for ReadOnly<'_> {
        fn drop(&mut self) {
            set_read_only(self.0, false);
        }
    }

    fn set_read_only(path: &Path, on: bool) {
        let mut permissions = std::fs::metadata(path).unwrap().permissions();
        permissions.set_readonly(on);
        std::fs::set_permissions(path, permissions).unwrap();
    }

    #[test]
    fn a_read_only_file_is_refused_and_named_as_one() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, path) = GRAMMAR.open_copy(dir.path());
        session.apply(moved(2, 12.5)).unwrap();
        let before = contents(dir.path());

        let flag = ReadOnly::new(&path);
        let refused = session.save_to(None);
        drop(flag);

        assert_eq!(
            refused.expect_err("the file is read-only").to_string(),
            format!(
                "{} was not saved because it is read-only. {STANDS}",
                path.display()
            )
        );
        assert_eq!(contents(dir.path()), before);
        assert_still_open(&session);
        let saved = session.save_to(None).expect("save once it is writable");

        let flag = ReadOnly::new(&path);
        let refused = session.restore(saved.backup.expect("a backup"), false, |_| {});
        drop(flag);
        assert_eq!(
            refused.expect_err("the file is read-only").to_string(),
            format!(
                "{} was not saved because it is read-only. Your file is as it was.",
                path.display()
            )
        );
    }
}
