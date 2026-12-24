//! Saving over a file Windows will not give the details of.
#![cfg(windows)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use sgf_core::archive;
use sgf_core::document;
use sgf_core::ops::Op;
use sgf_core::session::{DiskChange, Session};

use crate::common::SAMPLE_4_5;

/// Everyone, by the id it has in every language of Windows.
const EVERYONE: &str = "*S-1-1-0";

/// Rights denied on some paths, given back when this drops, a failed test included.
struct Denied(Vec<PathBuf>);

impl Denied {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn deny(&mut self, path: &Path, right: &str) {
        self.0.push(path.to_path_buf());
        let denied = icacls(path, "/deny", &format!("{EVERYONE}:({right})"));
        assert!(denied, "icacls could not deny {right} on {path:?}");
    }
}

impl Drop for Denied {
    fn drop(&mut self) {
        while let Some(path) = self.0.pop() {
            if !icacls(&path, "/remove:d", EVERYONE) {
                eprintln!("icacls could not give back the rights on {path:?}");
            }
        }
    }
}

fn icacls(path: &Path, action: &str, to: &str) -> bool {
    Command::new("icacls")
        .arg(path)
        .args([action, to])
        .output()
        .is_ok_and(|out| out.status.success())
}

fn files(dir: &Path) -> BTreeMap<OsString, Vec<u8>> {
    std::fs::read_dir(dir)
        .expect("list the folder")
        .map(|entry| entry.expect("a file"))
        .map(|e| (e.file_name(), std::fs::read(e.path()).expect("read")))
        .collect()
}

/// Takes the rights to `path`'s details away.
fn deny_details(path: &Path) -> impl FnOnce() + use<> {
    let mut denied = Denied::new();
    denied.deny(path, "RA");
    denied.deny(path.parent().expect("a folder"), "RD");
    move || drop(denied)
}

/// Puts a link to itself in `path`'s place, which nobody can look up, an administrator included.
fn link_to_itself(path: &Path) -> impl FnOnce() + use<> {
    let path = path.to_path_buf();
    let aside = tempfile::tempdir().expect("a temp dir");
    let kept = aside.path().join("kept.sav");
    std::fs::rename(&path, &kept).expect("move the file aside");
    std::os::windows::fs::symlink_file(&path, &path).expect("link the file to itself");
    move || {
        let there = std::fs::symlink_metadata(&path).expect("the link");
        assert!(there.is_symlink(), "the refused save replaced the link");
        std::fs::remove_file(&path).expect("remove the link");
        std::fs::rename(&kept, &path).expect("put the file back");
        drop(aside);
    }
}

/// An administrator, as CI's user is, reads the details whatever the rights say, and only an
/// administrator can be sure to make a link. So each kind of user has a way of its own.
#[test]
fn a_file_whose_details_are_refused_is_not_written_over() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let denied = dir.path().join("probe");
    std::fs::write(&denied, "probe").expect("write the probe");
    let give_back = deny_details(&denied);
    let rights_count = std::fs::metadata(&denied).is_err();
    give_back();
    if rights_count {
        refused_save(deny_details);
    } else {
        refused_save(link_to_itself);
    }
}

fn refused_save<Undo: FnOnce()>(refuse: impl FnOnce(&Path) -> Undo) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("game.sav");
    std::fs::copy(SAMPLE_4_5, &path).expect("copy the sample");
    let mut session = Session::open(&path).expect("open the copy");
    let system = *session.graph().systems.keys().next().expect("a system");
    let node = &session.graph().systems[&system];
    let moved = Op::MoveSystem {
        system,
        x: node.x + 1.0,
        y: node.y,
    };
    session.apply(moved).expect("move a system");
    let before = files(dir.path());

    let give_back = refuse(&path);
    let details = std::fs::metadata(&path).expect_err("the file's details are refused");
    assert_ne!(details.kind(), io::ErrorKind::NotFound);
    let change = session.disk_change();
    let saved = session.save_to(None);
    let new_name = dir.path().join("new-name.sav");
    let saved_as = session.clone().save_as(&new_name);
    give_back();

    assert_eq!(change, DiskChange::Unchanged, "nobody said it is gone");
    match saved {
        Err(document::Error::Archive(archive::Error::NotSaved {
            path: at, source, ..
        })) => {
            assert_eq!(at, path);
            assert_eq!(source.kind(), details.kind());
        }
        other => panic!("the save was not refused: {other:?}"),
    }
    assert!(session.is_dirty(), "the edit is still unsaved");
    assert_eq!(session.history().undo.len(), 1, "and still open");

    assert_eq!(saved_as.expect("save to a new name").backup, None);
    std::fs::remove_file(&new_name).expect("remove the new file");
    assert!(
        files(dir.path()) == before,
        "the refused save changed the folder"
    );

    let retried = session
        .save_to(None)
        .expect("save once the rights are back");
    let backup = retried.backup.expect("a backup of the opened file");
    assert_eq!(
        Some(&std::fs::read(backup).expect("read the backup")),
        before.get(path.file_name().expect("a name"))
    );
}
