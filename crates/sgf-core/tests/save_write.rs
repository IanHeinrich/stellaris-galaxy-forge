//! Writing a save over the player's file: the backup it keeps, and the file it leaves
//! when the write fails.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use sgf_core::archive::{self, RawSave};
use sgf_core::message::Message;
use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common::{SAMPLE, files_in};

/// A copy of the 4.4 sample in `dir`, opened from that copy.
fn open_copy(dir: &Path) -> (Session, PathBuf) {
    let path = dir.join("4.4-early.sav");
    std::fs::copy(SAMPLE, &path).unwrap();
    (Session::open(&path).expect("open the copy"), path)
}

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
        &path,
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
