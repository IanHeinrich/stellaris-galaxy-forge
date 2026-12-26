//! Keeping a backup whatever a save prunes: the rename that marks it, what still reads it, and
//! that no rename takes the place of another backup.
use std::path::{Path, PathBuf};

use sgf_core::backup::{self, BACKUP_CAP, BackupMark, BackupRow};
use sgf_core::document;
use sgf_core::export;
use sgf_core::ops::Op;
use sgf_core::session::{SaveConsent, Session};
use tempfile::TempDir;

use crate::common::contents;

/// The third is in the densest stretch of the middle, so the next save prunes it.
const STAMPS: [&str; BACKUP_CAP] = [
    "20260101-000000",
    "20260201-000000",
    "20260201-000001",
    "20260301-000000",
    "20260401-000000",
    "20260501-000000",
    "20260601-000000",
    "20260701-000000",
];
const DENSEST: &str = STAMPS[2];

/// A scenario in a folder of its own with a backup at each of some stamps.
struct Scenario {
    dir: TempDir,
    path: PathBuf,
}

impl Scenario {
    fn with(stamps: &[&str]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("map.txt");
        std::fs::write(&path, scenario("now")).unwrap();
        let on = Self { dir, path };
        for stamp in stamps {
            std::fs::write(on.backup(stamp), scenario(stamp)).unwrap();
        }
        on
    }

    fn backup(&self, stamp: &str) -> PathBuf {
        self.dir.path().join(format!("map.txt.bak-{stamp}"))
    }

    fn save(&self, name: &str) -> PathBuf {
        let saved = export::write_scenario(&self.path, &scenario(name)).expect("save");
        saved.backup.expect("a backup")
    }

    fn rows(&self) -> Vec<BackupRow> {
        backup::list(&self.path, None)
    }

    /// How many of the backups pruning may delete.
    fn loose(&self) -> usize {
        self.rows().iter().filter(|row| !row.kept).count()
    }
}

/// A scenario holding nothing but its name.
fn scenario(name: &str) -> Vec<u8> {
    format!("static_galaxy_scenario = {{\n\tname = \"{name}\"\n}}\n").into_bytes()
}

#[test]
fn a_kept_backup_outlives_every_save_and_takes_no_place_from_the_others() {
    let on = Scenario::with(&STAMPS);
    let loose = on.backup(DENSEST);
    let before = contents(on.dir.path());

    let kept = backup::keep(&loose, true).expect("keep");

    assert_eq!(kept, on.backup("20260201-000001-kept"));
    let mut expected = before.clone();
    let moved = expected.remove("map.txt.bak-20260201-000001").unwrap();
    expected.insert("map.txt.bak-20260201-000001-kept".to_owned(), moved);
    assert_eq!(contents(on.dir.path()), expected, "nothing but its name");

    for i in 0..20 {
        on.save(&format!("save {i}"));
    }

    let rows = on.rows();
    assert_eq!(on.loose(), BACKUP_CAP, "it is not one of them");
    assert_eq!(rows.len(), BACKUP_CAP + 1);
    let row = rows.iter().find(|row| row.kept).expect("the kept one");
    assert_eq!(Path::new(&row.path), kept);
    assert_eq!(row.replaced, "2026-02-01T00:00:01");
    assert_eq!(row.mark, None);
    assert_eq!(std::fs::read(&kept).unwrap(), scenario(DENSEST));
}

#[test]
fn a_backup_let_go_is_pruned_like_any_other() {
    let on = Scenario::with(&STAMPS);
    let loose = on.backup(DENSEST);
    let kept = backup::keep(&loose, true).expect("keep");
    on.save("one");
    assert_eq!(on.rows().len(), BACKUP_CAP + 1);

    assert_eq!(backup::keep(&kept, false).expect("let go"), loose);
    assert!(loose.exists() && !kept.exists());
    assert!(on.rows().iter().all(|row| !row.kept));

    on.save("two");
    assert!(!loose.exists(), "the densest stretch goes first");
    assert_eq!(on.rows().len(), BACKUP_CAP);
}

#[test]
fn a_kept_original_is_still_the_original() {
    let on = Scenario::with(&STAMPS);
    let kept = backup::keep(&on.backup(STAMPS[0]), true).expect("keep");

    for i in 0..20 {
        on.save(&format!("save {i}"));
        let rows = on.rows();
        let original = rows.last().unwrap();
        assert_eq!(Path::new(&original.path), kept);
        assert_eq!(original.mark, Some(BackupMark::Original));
        assert!(original.kept);
        assert!(rows.iter().rev().skip(1).all(|row| row.mark.is_none()));
    }
    assert_eq!(on.loose(), BACKUP_CAP);
}

#[test]
fn a_backup_open_as_a_copy_outlives_saving_the_copy_over_the_file() {
    type Save = fn(&mut Session, &Path);
    let as_its_file: Save = |copy, path| drop(copy.save_as(path).expect("save as"));
    let as_a_copy: Save = |copy, path| drop(copy.save_copy_with(path, |_| {}).expect("save"));
    for save in [as_its_file, as_a_copy] {
        let on = Scenario::with(&STAMPS);
        let backup = on.backup(DENSEST);
        let mut copy = Session::open_copy(&on.path, &backup).expect("open a copy");

        save(&mut copy, &on.path);

        assert_eq!(on.rows().len(), BACKUP_CAP, "another was pruned");
        assert_eq!(std::fs::read(&backup).unwrap(), scenario(DENSEST));
    }
}

/// Saving first is one of the answers to opening a backup, so the save must leave that one.
#[test]
fn a_backup_about_to_be_opened_outlives_the_save_before_it() {
    for kept in [false, true] {
        let on = Scenario::with(&STAMPS);
        let loose = on.backup(DENSEST);
        let mut asked = loose.clone();
        if kept {
            asked = backup::keep(&loose, true).expect("keep");
            backup::keep(&asked, false).expect("let go");
        }
        let mut open = Session::open(&on.path).expect("open");
        open.apply(Op::SetHeaderField {
            key: "priority".to_owned(),
            value: Some("7".to_owned()),
        })
        .expect("edit");

        open.save_sparing(None, Some(&asked), SaveConsent::default(), |_| {})
            .expect("save in place");

        assert_eq!(on.rows().len(), BACKUP_CAP, "another was pruned");
        let copy = Session::open_copy(&on.path, &asked).expect("open a copy");
        assert_eq!(copy.doc().original(), scenario(DENSEST));
    }
}

#[test]
fn a_backup_let_go_while_it_is_open_as_a_copy_outlives_saving_the_copy() {
    let on = Scenario::with(&STAMPS);
    let loose = on.backup(DENSEST);
    let kept = backup::keep(&loose, true).expect("keep");
    let mut copy = Session::open_copy(&on.path, &kept).expect("open a copy");
    backup::keep(&kept, false).expect("let go");

    copy.save_as(&on.path).expect("save as");

    assert_eq!(std::fs::read(&loose).unwrap(), scenario(DENSEST));
}

#[test]
fn a_copy_saved_as_a_file_prunes_like_any_other_from_then_on() {
    let on = Scenario::with(&STAMPS);
    let backup = on.backup(DENSEST);
    let mut copy = Session::open_copy(&on.path, &backup).expect("open a copy");
    copy.save_as(&on.path).expect("save as");
    // One each side of it, a second away, so it is in the densest stretch again.
    for stamp in [STAMPS[1], "20260201-000002"] {
        std::fs::write(on.backup(stamp), scenario(stamp)).unwrap();
    }

    copy.apply(Op::SetHeaderField {
        key: "priority".to_owned(),
        value: Some("7".to_owned()),
    })
    .expect("edit");
    copy.save_to(None).expect("save in place");

    assert!(!backup.exists(), "the densest stretch goes first");
    assert_eq!(on.rows().len(), BACKUP_CAP);
}

#[test]
fn restoring_a_kept_backup_leaves_it_kept() {
    let on = Scenario::with(&STAMPS);
    let kept = backup::keep(&on.backup(DENSEST), true).expect("keep");

    let restored = backup::restore(&on.path, &kept, |_| {}).expect("restore");

    assert_eq!(std::fs::read(&on.path).unwrap(), scenario(DENSEST));
    assert_eq!(std::fs::read(&kept).unwrap(), scenario(DENSEST));
    assert_eq!(
        std::fs::read(restored.backup.unwrap()).unwrap(),
        scenario("now")
    );
    assert_eq!(on.rows().iter().filter(|row| row.kept).count(), 1);
}

#[test]
fn a_kept_backup_and_one_of_the_same_stamp_are_never_taken_for_each_other() {
    let on = Scenario::with(&["20260101-000000", "20260201-000000", "20260301-000000"]);
    let loose = on.backup("20260201-000000");
    let kept = on.backup("20260201-000000-kept");
    std::fs::write(&kept, scenario("the kept one")).unwrap();
    let before = contents(on.dir.path());

    for (from, keep, taken) in [(&loose, true, &kept), (&kept, false, &loose)] {
        let refused = backup::keep(from, keep);
        assert!(
            matches!(&refused, Err(document::Error::BackupNameTaken { path }) if path == taken),
            "{refused:?}"
        );
        assert_eq!(contents(on.dir.path()), before);
    }

    let listed: Vec<_> = on
        .rows()
        .into_iter()
        .map(|row| (row.file_name, row.kept, row.mark.is_some()))
        .collect();
    assert_eq!(
        listed,
        [
            ("map.txt.bak-20260301-000000".to_owned(), false, false),
            ("map.txt.bak-20260201-000000-kept".to_owned(), true, false),
            ("map.txt.bak-20260201-000000".to_owned(), false, false),
            ("map.txt.bak-20260101-000000".to_owned(), false, true),
        ]
    );
    for (backup, holds) in [(&kept, "the kept one"), (&loose, "20260201-000000")] {
        backup::restore(&on.path, backup, |_| {}).expect("restore");
        assert_eq!(std::fs::read(&on.path).unwrap(), scenario(holds));
    }
}

/// The original and the backup of the same stamp that is kept: the one no save prunes for being
/// the earliest is the one marked.
#[test]
fn of_two_first_backups_of_one_stamp_the_one_not_kept_is_the_original() {
    let on = Scenario::with(&["20260101-000000", "20260101-000000-kept"]);
    let listed: Vec<_> = on
        .rows()
        .iter()
        .map(|row| (row.kept, row.mark.is_some()))
        .collect();
    assert_eq!(listed, [(true, false), (false, true)]);
}

#[test]
fn a_backup_already_as_asked_is_left_as_it_is() {
    let on = Scenario::with(&["20260101-000000", "20260201-000000-kept"]);
    let before = contents(on.dir.path());
    for (stamp, keep) in [("20260101-000000", false), ("20260201-000000-kept", true)] {
        let backup = on.backup(stamp);
        assert_eq!(backup::keep(&backup, keep).expect("no change"), backup);
    }
    assert_eq!(contents(on.dir.path()), before);
}

#[test]
fn only_a_backup_that_is_there_can_be_kept_or_let_go() {
    let on = Scenario::with(&["20260101-000000"]);
    for stamp in [
        "junk",
        "junk-kept",
        "-kept",
        "20261308-204000-kept",
        "20260201-000000-kept-kept",
        "20260201-000000-kept-2",
        "20260201-000000-spare",
    ] {
        std::fs::write(on.backup(stamp), scenario(stamp)).unwrap();
    }
    let before = contents(on.dir.path());

    for name in before
        .keys()
        .filter(|name| *name != "map.txt.bak-20260101-000000")
    {
        for keep in [true, false] {
            let file = on.dir.path().join(name);
            let refused = backup::keep(&file, keep);
            assert!(
                matches!(&refused, Err(document::Error::NoBackup { path }) if *path == file),
                "{name}: {refused:?}"
            );
        }
    }
    assert_eq!(on.rows().len(), 1, "and none of them is listed");

    for (stamp, keep) in [
        ("20200101-000000", true),
        ("20200101-000000", false),
        ("20200101-000000-kept", true),
        ("20200101-000000-kept", false),
    ] {
        let gone = on.backup(stamp);
        let refused = backup::keep(&gone, keep);
        assert!(
            matches!(&refused, Err(document::Error::Io { path, source })
                if *path == gone && source.kind() == std::io::ErrorKind::NotFound),
            "{refused:?}"
        );
    }
    assert_eq!(contents(on.dir.path()), before);

    let folder = on.backup("20260301-000000");
    std::fs::create_dir(&folder).unwrap();
    let refused = backup::keep(&folder, true);
    assert!(
        matches!(refused, Err(document::Error::NoBackup { .. })),
        "{refused:?}"
    );
    assert!(folder.is_dir());
}

#[test]
fn no_document_is_written_under_a_kept_backups_name() {
    let on = Scenario::with(&["20260101-000000-kept"]);
    let kept = on.backup("20260101-000000-kept");
    let nested = on.dir.path().join(format!(
        "{}.bak-20260201-000000",
        kept.file_name().unwrap().to_str().unwrap()
    ));
    std::fs::write(&nested, scenario("nested")).unwrap();
    let new = on.dir.path().join("new.txt.bak-20260101-000000-1-kept");
    let mut session = Session::open(&on.path).expect("open");
    let mut opened = Session::open(&kept).expect("open the backup itself");
    let before = contents(on.dir.path());

    for refused in [
        session.save_as(&kept),
        session.save_as(&new),
        export::write_scenario(&kept, &scenario("over it")),
        backup::restore(&kept, &nested, |_| {}),
        opened.save_to(None),
        opened.restore(&nested, false, |_| {}),
    ] {
        assert!(
            matches!(refused, Err(document::Error::BackupName { .. })),
            "{refused:?}"
        );
    }
    assert_eq!(contents(on.dir.path()), before);
}

#[cfg(windows)]
#[test]
fn a_kept_name_in_another_case_is_read_and_let_go() {
    let on = Scenario::with(&["20260101-000000", "20260201-000000-KEPT"]);
    assert!(on.rows()[0].kept);
    let loose = backup::keep(&on.backup("20260201-000000-KEPT"), false).expect("let go");
    assert_eq!(loose, on.backup("20260201-000000"));
}

/// What Windows says of a file: read-only, or a mark the player put on it.
#[cfg(windows)]
#[test]
fn keeping_a_backup_changes_none_of_its_attributes_whether_it_lands_or_not() {
    use std::os::windows::fs::MetadataExt;
    let attributes = |path: &Path| std::fs::metadata(path).unwrap().file_attributes();
    let on = Scenario::with(&["20260101-000000", "20260201-000000"]);
    let loose = on.backup("20260201-000000");
    let mut permissions = std::fs::metadata(&loose).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&loose, permissions).unwrap();
    let before = attributes(&loose);

    let twin = on.backup("20260201-000000-kept");
    std::fs::write(&twin, b"another").unwrap();
    backup::keep(&loose, true).expect_err("the name is taken");
    assert_eq!(attributes(&loose), before);
    std::fs::remove_file(&twin).unwrap();

    let kept = backup::keep(&loose, true).expect("keep");
    assert_eq!(attributes(&kept), before);
    #[allow(clippy::permissions_set_readonly_false)]
    {
        let mut permissions = std::fs::metadata(&kept).unwrap().permissions();
        permissions.set_readonly(false);
        std::fs::set_permissions(&kept, permissions).unwrap();
    }
}

/// Another program has it open and lets nobody rename it.
#[cfg(windows)]
#[test]
fn a_backup_that_cannot_be_renamed_stays_as_it_was() {
    use std::os::windows::fs::OpenOptionsExt;
    const SHARE_READ: u32 = 1;
    let on = Scenario::with(&["20260101-000000", "20260201-000000"]);
    let loose = on.backup("20260201-000000");
    let before = contents(on.dir.path());
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .open(&loose)
        .unwrap();

    let refused = backup::keep(&loose, true);

    drop(held);
    assert!(
        matches!(&refused, Err(document::Error::Io { path, .. }) if *path == loose),
        "{refused:?}"
    );
    assert_eq!(contents(on.dir.path()), before);
}
