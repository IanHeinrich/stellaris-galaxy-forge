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
use sgf_core::session::Session;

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

#[test]
fn a_file_whose_details_are_refused_is_not_written_over() {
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

    let mut denied = Denied::new();
    denied.deny(&path, "RA");
    denied.deny(dir.path(), "RD");
    let details = std::fs::metadata(&path).expect_err("the file's details are refused");
    assert_eq!(details.kind(), io::ErrorKind::PermissionDenied);
    let saved = session.save_to(None);
    let new_name = dir.path().join("new-name.sav");
    let saved_as = session.clone().save_as(&new_name);
    drop(denied);

    match saved {
        Err(document::Error::Archive(archive::Error::Io { path: at, source })) => {
            assert_eq!(at, path);
            assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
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
