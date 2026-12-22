//! Listing a file's backups and putting one back: what each holds, what a restore leaves,
//! and that one which is refused or fails touches nothing.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use sgf_core::archive;
use sgf_core::backup::{self, BackupCause, BackupHolds, BackupMark, BackupRow};
use sgf_core::document::{self, SaveOutcome};
use sgf_core::export;
use sgf_core::format::save::ring_world::RingWorldTypes;
use sgf_core::ops::{Op, SystemRadii};
use sgf_core::projections::galaxy::{LocalisedNames, StarClasses};
use sgf_core::session::{DiskChange, Session};

use crate::common::fixture::GRAMMAR;
use crate::common::references::{entity, patch};
use crate::common::{SAMPLE, SAMPLE_4_5, files_in, holds, open_copy};

/// Every file in `dir`: its bytes and when it was last written.
fn contents(dir: &Path) -> BTreeMap<String, (Vec<u8>, SystemTime)> {
    files_in(dir, "")
        .into_iter()
        .map(|name| {
            let path = dir.join(&name);
            let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
            (name, (std::fs::read(&path).unwrap(), modified))
        })
        .collect()
}

/// Move `system` to `x` and save in place; the backup that made.
fn save_a_move(session: &mut Session, system: u32, x: f64) -> PathBuf {
    let y = 60.0;
    session.apply(Op::MoveSystem { system, x, y }).unwrap();
    session.save_to(None).expect("save").backup.expect("backup")
}

fn restore(path: &Path, backup: &Path) -> Result<SaveOutcome, document::Error> {
    backup::restore(path, backup, |_| {})
}

fn paths(rows: &[BackupRow]) -> Vec<PathBuf> {
    rows.iter().map(|row| PathBuf::from(&row.path)).collect()
}

#[test]
fn backups_list_newest_first_with_what_each_holds() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let mut made: Vec<PathBuf> = [-150.0, -140.0, -130.0]
        .map(|x| save_a_move(&mut session, 0, x))
        .into();
    made.reverse();

    let rows = backup::list(&path, None);

    assert_eq!(paths(&rows), made);
    for (row, backup) in rows.iter().zip(&made) {
        assert_eq!(row.size, std::fs::metadata(backup).unwrap().len());
        assert_eq!(*row.file_name, *backup.file_name().unwrap());
        let BackupHolds::Save { meta } = &row.holds else {
            panic!("{row:?}");
        };
        assert_eq!(meta.date, "2206.11.16");
        assert_eq!(row.record, None);
    }
    let marks: Vec<_> = rows.iter().map(|row| row.mark).collect();
    assert_eq!(marks, [None, None, Some(BackupMark::Original)]);

    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        backup::list(&path, None),
        rows,
        "a file that is gone lists its own"
    );
}

#[test]
fn a_file_lists_only_what_is_stamped_as_its_own_backup_in_the_order_of_the_stamps() {
    let dir = tempfile::tempdir().unwrap();
    for name in [
        "map.txt",
        "map.txt.bak-20261208-204000",
        "map.txt.bak-20261208-204000-10",
        "map.txt.bak-20261208-204000-9",
        "map.txt.bak-20261207-235959",
        "map.txt.bak-junk",
        "map.txt.bak-20261308-204000",
        "other.txt.bak-20261208-204000",
    ] {
        std::fs::write(dir.path().join(name), GRAMMAR.bytes()).unwrap();
    }
    std::fs::write(dir.path().join("map.txt.bak-20261206-000000"), b"").unwrap();

    let rows = backup::list(&dir.path().join("map.txt"), None);

    let listed: Vec<_> = rows
        .iter()
        .map(|row| (row.file_name.as_str(), row.replaced.as_str(), &row.holds))
        .collect();
    assert_eq!(
        listed,
        [
            (
                "map.txt.bak-20261208-204000-10",
                "2026-12-08T20:40:00",
                &BackupHolds::Scenario
            ),
            (
                "map.txt.bak-20261208-204000-9",
                "2026-12-08T20:40:00",
                &BackupHolds::Scenario
            ),
            (
                "map.txt.bak-20261208-204000",
                "2026-12-08T20:40:00",
                &BackupHolds::Scenario
            ),
            (
                "map.txt.bak-20261207-235959",
                "2026-12-07T23:59:59",
                &BackupHolds::Scenario
            ),
            (
                "map.txt.bak-20261206-000000",
                "2026-12-06T00:00:00",
                &BackupHolds::Unreadable
            ),
        ]
    );
}

#[test]
fn restoring_a_save_and_then_what_it_displaced_undoes_it_byte_for_byte() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let original = save_a_move(&mut session, 0, -150.0);
    save_a_move(&mut session, 0, -140.0);
    let edited = std::fs::read(&path).unwrap();
    let mut progress = Vec::new();

    let restored = backup::restore(&path, &original, |f| progress.push(f)).expect("restore");

    assert_eq!(
        std::fs::read(&path).unwrap(),
        std::fs::read(SAMPLE).unwrap()
    );
    let displaced = restored.backup.expect("the edited save is a backup");
    assert_eq!(std::fs::read(&displaced).unwrap(), edited);
    assert!(restored.written);
    let replaced = backup::list(&path, None).pop().unwrap().replaced;
    assert_eq!(restored.cause, BackupCause::Restore { replaced });
    assert!(progress.is_sorted(), "{progress:?}");
    assert_eq!(progress.last(), Some(&1.0));

    let undone = restore(&path, &displaced).expect("undo the restore");
    assert_eq!(std::fs::read(&path).unwrap(), edited);
    assert_eq!(
        std::fs::read(undone.backup.unwrap()).unwrap(),
        std::fs::read(SAMPLE).unwrap()
    );
}

#[test]
fn restoring_a_scenario_keeps_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let original = save_a_move(&mut session, 2, 12.5);
    let edited = std::fs::read(&path).unwrap();

    let restored = restore(&path, &original).expect("restore");

    assert_eq!(std::fs::read(&path).unwrap(), GRAMMAR.bytes());
    assert_eq!(std::fs::read(restored.backup.unwrap()).unwrap(), edited);
}

#[test]
fn restoring_what_the_file_already_holds_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let original = save_a_move(&mut session, 0, -150.0);
    restore(&path, &original).expect("restore");
    let before = contents(dir.path());

    let again = restore(&path, &original).expect("restore again");

    assert!(!again.written);
    assert_eq!(again.backup, None);
    assert_eq!(contents(dir.path()), before);
}

#[test]
fn a_file_that_is_gone_is_written_again_with_no_backup() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let original = save_a_move(&mut session, 0, -150.0);
    std::fs::remove_file(&path).unwrap();

    let restored = restore(&path, &original).expect("restore");

    assert!(restored.written);
    assert_eq!(restored.backup, None);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        std::fs::read(SAMPLE).unwrap()
    );
}

/// Which of the backups at `stamps` go to make room for a ninth, made by restoring the one at
/// `restored` or by a save.
fn gone_for_a_ninth<'a>(stamps: [&'a str; 8], restored: Option<&str>) -> Vec<&'a str> {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let named = |stamp: &str| dir.path().join(format!("scenario_grammar.txt.bak-{stamp}"));
    for stamp in stamps {
        let bytes = [b"# ", stamp.as_bytes(), b"\n", &GRAMMAR.bytes()].concat();
        std::fs::write(named(stamp), bytes).unwrap();
    }
    let made = match restored {
        Some(stamp) => restore(&path, &named(stamp)).expect("restore").backup,
        None => Some(save_a_move(&mut session, 2, 12.5)),
    };
    let left = paths(&backup::list(&path, None));
    assert_eq!(left.len(), 8, "{left:?}");
    assert!(left.contains(&made.unwrap()), "the one made stays");
    assert_eq!(left[7], named(stamps[0]), "the original stays");
    stamps
        .into_iter()
        .filter(|stamp| !left.contains(&named(stamp)))
        .collect()
}

/// The third is in the densest stretch of the middle, so it goes first.
#[test]
fn making_room_for_a_restore_leaves_the_original_and_the_backup_restored() {
    const STAMPS: [&str; 8] = [
        "20260101-000000",
        "20260201-000000",
        "20260201-000001",
        "20260301-000000",
        "20260401-000000",
        "20260501-000000",
        "20260601-000000",
        "20260701-000000",
    ];

    assert_eq!(gone_for_a_ninth(STAMPS, None), ["20260201-000001"]);
    assert_eq!(
        gone_for_a_ninth(STAMPS, Some("20260201-000001")),
        ["20260201-000000"]
    );
    assert_eq!(
        gone_for_a_ninth(STAMPS, Some("20260101-000000")),
        ["20260201-000001"]
    );
}

/// The three newest come from a clock that was fast, so one stamped today is in the middle,
/// and in its densest stretch.
#[test]
fn the_backup_just_made_stays_whatever_its_place() {
    const STAMPS: [&str; 8] = [
        "11000101-000000",
        "13000101-000000",
        "15000101-000000",
        "17000101-000000",
        "19000101-000000",
        "21000101-000000",
        "21000102-000000",
        "21000103-000000",
    ];

    assert_eq!(gone_for_a_ninth(STAMPS, None), ["19000101-000000"]);
    assert_eq!(
        gone_for_a_ninth(STAMPS, Some("19000101-000000")),
        ["13000101-000000"]
    );
}

#[test]
fn a_first_backup_from_a_fast_clock_stays_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let original = dir.path().join("scenario_grammar.txt.bak-21000101-000000");
    std::fs::write(&original, GRAMMAR.bytes()).unwrap();

    for x in 0..10 {
        let made = save_a_move(&mut session, 2, 12.5 + f64::from(x));

        let rows = backup::list(&path, None);
        let listed = paths(&rows);
        assert_eq!(listed.first(), Some(&made));
        assert_eq!(listed.last(), Some(&original));
        assert_eq!(rows.last().unwrap().mark, Some(BackupMark::Original));
    }
}

/// Damage a byte half way into the file, which is inside its `gamestate`.
fn damage(path: &Path) {
    let mut bytes = std::fs::read(path).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 0xff;
    std::fs::write(path, bytes).unwrap();
}

fn truncate(path: &Path) {
    let mut bytes = std::fs::read(path).unwrap();
    bytes.truncate(bytes.len() / 2);
    std::fs::write(path, bytes).unwrap();
}

#[test]
fn a_damaged_backup_is_refused_and_nothing_is_touched() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let damaged = save_a_move(&mut session, 0, -150.0);
    let truncated = save_a_move(&mut session, 0, -140.0);
    let text = save_a_move(&mut session, 0, -130.0);
    damage(&damaged);
    truncate(&truncated);
    std::fs::write(&text, GRAMMAR.bytes()).unwrap();
    let (mut session, scenario) = GRAMMAR.open_copy(dir.path());
    let empty = save_a_move(&mut session, 2, 12.5);
    let binary = save_a_move(&mut session, 2, 13.5);
    std::fs::write(&empty, b"").unwrap();
    std::fs::write(&binary, b"\xff\xfe\x00\x01").unwrap();
    let before = contents(dir.path());

    for (path, backup) in [
        (&path, &damaged),
        (&path, &truncated),
        (&path, &text),
        (&scenario, &empty),
        (&scenario, &binary),
    ] {
        let refused = restore(path, backup);
        assert!(
            matches!(&refused, Err(document::Error::BackupUnreadable { path, .. }) if path == backup),
            "{refused:?}"
        );
    }
    assert_eq!(contents(dir.path()), before);

    let rows = backup::list(&path, None);
    assert_eq!(rows[0].holds, BackupHolds::Unreadable);
    assert_eq!(rows[1].holds, BackupHolds::Unreadable);
    assert!(
        matches!(&rows[2].holds, BackupHolds::Save { meta } if meta.date == "2206.11.16"),
        "listing reads no gamestate: {:?}",
        rows[2]
    );
}

#[test]
fn restoring_over_a_scenario_broken_by_hand_is_undone() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let original = save_a_move(&mut session, 2, 12.5);
    let broken = b"static_galaxy_scenario = {\n\tname = \"half typed\n";
    std::fs::write(&path, broken).unwrap();
    let displaced = restore(&path, &original).expect("restore").backup.unwrap();
    let mut session = Session::open(&path).expect("open the restored scenario");
    let before = contents(dir.path());

    let refused = session.restore(&displaced, false, |_| {});

    assert!(
        matches!(refused, Err(document::Error::BackupUnreadable { .. })),
        "an open scenario must still open: {refused:?}"
    );
    assert_eq!(contents(dir.path()), before);

    restore(&path, &displaced).expect("undo the restore");
    assert_eq!(std::fs::read(&path).unwrap(), broken);
}

#[test]
fn a_scenario_with_a_comment_in_an_old_encoding_is_restored() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("map.txt");
    let backup = dir.path().join("map.txt.bak-20260101-000000");
    let latin = [b"# caf\xe9\n".to_vec(), GRAMMAR.bytes()].concat();
    std::fs::write(&path, GRAMMAR.bytes()).unwrap();
    std::fs::write(&backup, &latin).unwrap();

    restore(&path, &backup).expect("restore");

    assert_eq!(std::fs::read(&path).unwrap(), latin);
}

#[test]
fn a_file_that_is_no_backup_of_this_one_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let own = save_a_move(&mut session, 2, 12.5);
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    let moved = elsewhere.join(own.file_name().unwrap());
    std::fs::copy(&own, &moved).unwrap();
    let copied = |name: &str| {
        let to = dir.path().join(name);
        std::fs::copy(&own, &to).unwrap();
        to
    };
    let others = [
        copied("other.txt.bak-20261208-204000"),
        copied("scenario_grammar.txt.bak-junk"),
        copied("scenario_grammar.txt"),
        moved,
    ];

    for other in others {
        let refused = restore(&path, &other);
        assert!(
            matches!(&refused, Err(document::Error::NotABackup { backup, .. }) if *backup == other),
            "{refused:?}"
        );
    }
    let gone = dir.path().join("scenario_grammar.txt.bak-20200101-000000");
    let refused = restore(&path, &gone);
    assert!(
        matches!(&refused, Err(document::Error::Io { path, .. }) if *path == gone),
        "{refused:?}"
    );
}

#[cfg(windows)]
#[test]
#[allow(clippy::permissions_set_readonly_false)]
fn a_restore_that_cannot_replace_the_file_leaves_it_and_its_backups() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let original = save_a_move(&mut session, 0, -150.0);
    let mut permissions = std::fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&path, permissions.clone()).unwrap();
    let before = contents(dir.path());

    let closed = restore(&path, &original);
    let open = session.restore(&original, false, |_| {});

    let after = contents(dir.path());
    permissions.set_readonly(false);
    std::fs::set_permissions(&path, permissions).unwrap();
    assert!(closed.is_err(), "{closed:?}");
    assert!(open.is_err(), "{open:?}");
    assert_eq!(after, before);
    assert_eq!(session.graph().systems[&0].x, -150.0, "the session stands");
    assert_eq!(session.history().undo.len(), 1);
}

#[cfg(windows)]
#[test]
fn a_file_named_in_another_case_has_the_same_backups() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, _) = GRAMMAR.open_copy(dir.path());
    let original = save_a_move(&mut session, 2, 12.5);
    let shouted = dir.path().join("SCENARIO_GRAMMAR.TXT");

    assert_eq!(
        paths(&backup::list(&shouted, None)),
        std::slice::from_ref(&original)
    );
    restore(&shouted, &original).expect("restore");
}

#[cfg(windows)]
#[test]
fn a_name_windows_reads_as_a_backups_is_one() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let own = save_a_move(&mut session, 2, 12.5);
    let before = contents(dir.path());

    for name in [
        "new.txt.BAK-20261208-204000",
        "new.txt.bak-20261208-204000.",
        "new.txt.Bak-20261208-204000-2 . ",
    ] {
        let refused = session.save_as(dir.path().join(name));
        assert!(
            matches!(refused, Err(document::Error::BackupName { .. })),
            "{name:?}: {refused:?}"
        );
    }
    assert_eq!(contents(dir.path()), before);

    let shouted = dir.path().join("scenario_grammar.txt.BAK-20260101-000000");
    std::fs::rename(&own, &shouted).unwrap();
    assert_eq!(
        paths(&backup::list(&path, None)),
        std::slice::from_ref(&shouted)
    );
    restore(&path, &shouted).expect("restore");
}

#[test]
fn a_file_named_as_a_backup_is_never_restored_over() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, _) = GRAMMAR.open_copy(dir.path());
    let own = save_a_move(&mut session, 2, 12.5);
    let nested = dir.path().join(format!(
        "{}.bak-20260101-000000",
        own.file_name().unwrap().to_str().unwrap()
    ));
    std::fs::write(&nested, [b"# older\n".to_vec(), GRAMMAR.bytes()].concat()).unwrap();
    let mut opened = Session::open(&own).expect("open the backup itself");
    let before = contents(dir.path());

    for refused in [
        restore(&own, &nested),
        opened.restore(&nested, false, |_| {}),
    ] {
        assert!(
            matches!(&refused, Err(document::Error::BackupName { path }) if *path == own),
            "{refused:?}"
        );
    }
    assert_eq!(contents(dir.path()), before);
}

#[test]
fn a_session_restores_its_own_file_and_is_read_again_from_it() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let radii = SystemRadii {
        min_inner: 160.0,
        ..SystemRadii::VANILLA
    };
    let stars = StarClasses {
        bodies: Some(["pc_modded_star".to_owned()].into()),
        ..StarClasses::default()
    };
    let rings = RingWorldTypes::new([("modded_ring".to_owned(), true)]);
    session.set_radii(radii);
    session.set_star_classes(stars.clone());
    session.set_ring_world_types(rings.clone());
    session.set_names(LocalisedNames::new(|key| Some(format!("the {key}"))));
    let original = save_a_move(&mut session, 0, -150.0);
    let saved = std::fs::read(&path).unwrap();
    let (x, y) = (-140.0, 60.0);
    session.apply(Op::MoveSystem { system: 0, x, y }).unwrap();
    let before = contents(dir.path());

    let refused = session.restore(&original, false, |_| {});

    assert!(
        matches!(refused, Err(document::Error::UnsavedEdits)),
        "{refused:?}"
    );
    assert_eq!(contents(dir.path()), before);
    assert!(session.is_dirty(), "the edit is still open");

    let restored = session.restore(&original, true, |_| {}).expect("restore");

    assert_eq!(restored.path, path);
    assert_eq!(std::fs::read(restored.backup.unwrap()).unwrap(), saved);
    assert!(!session.is_dirty());
    assert_eq!(session.disk_change(), DiskChange::Unchanged);
    assert_eq!(session.path(), Some(path.as_path()));
    assert!(session.history().undo.is_empty() && session.history().redo.is_empty());
    assert_eq!(session.radii(), radii);
    assert_eq!(**session.star_classes(), stars);
    assert_eq!(*session.ring_world_types(), rings);
    let graph = session.graph();
    let named = graph.systems.values().find(|s| !s.name.literal).unwrap();
    let shown = format!("the {}", named.name.key);
    assert_eq!(graph.shown_name(&named.name), shown);
    let sample = Session::open(SAMPLE).unwrap();
    assert!(holds(&session, sample.doc().original()));
    assert_eq!(session.graph().systems, sample.graph().systems);

    save_a_move(&mut session, 0, -130.0);
    assert_eq!(session.disk_change(), DiskChange::Unchanged);
}

#[test]
fn a_session_restored_over_what_something_else_wrote_is_unchanged_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    let original = save_a_move(&mut session, 2, 12.5);
    let outside = [GRAMMAR.bytes(), b"# written by something else\n".to_vec()].concat();
    std::fs::write(&path, &outside).unwrap();
    assert_eq!(session.disk_change(), DiskChange::Changed);

    let restored = session.restore(&original, false, |_| {}).expect("restore");
    assert_eq!(std::fs::read(restored.backup.unwrap()).unwrap(), outside);
    assert_eq!(session.disk_change(), DiskChange::Unchanged);

    save_a_move(&mut session, 2, 30.0);
    std::fs::write(&path, GRAMMAR.bytes()).unwrap();
    let same = session.restore(&original, false, |_| {}).expect("restore");
    assert!(!same.written, "it was put back already");
    assert_eq!(session.disk_change(), DiskChange::Unchanged);
    assert!(holds(&session, &GRAMMAR.bytes()));
}

/// A colony names planet 99999, which a save would refuse to write.
#[test]
fn a_broken_link_the_player_already_had_is_restored_without_a_word() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("4.5-day-one.sav");
    let mut doc = document::Document::load(SAMPLE_4_5).expect("the sample");
    let colony = entity(&doc, "colony", None, 0);
    patch(&mut doc, colony, "reference=2\n", "reference=99999\n");
    doc.save_as(&path).expect("write the broken save");
    let broken = std::fs::read(&path).unwrap();
    std::fs::copy(SAMPLE_4_5, &path).unwrap();
    let backup = dir.path().join("4.5-day-one.sav.bak-20260101-000000");
    std::fs::write(&backup, &broken).unwrap();

    let mut session = Session::open(&path).expect("open the sound save");
    let restored = session.restore(&backup, false, |_| {}).expect("restore");

    assert!(restored.findings.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), broken);
    save_a_move(&mut session, 0, -150.0);
}

/// Its members are whole, so only opening it finds the unclosed brace.
#[test]
fn a_session_refuses_a_backup_it_could_not_open_before_writing() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = open_copy(dir.path());
    let backup = dir.path().join("4.4-early.sav.bak-20260101-000000");
    archive::write_sav(&backup, std::iter::once(b"a={".as_slice()), b"date=\"1\"").unwrap();
    let before = contents(dir.path());

    let refused = session.restore(&backup, false, |_| {});

    assert!(
        matches!(refused, Err(document::Error::BackupUnreadable { .. })),
        "{refused:?}"
    );
    assert_eq!(contents(dir.path()), before);
    assert!(holds(&session, session.doc().original()));

    restore(&path, &backup).expect("its bytes are whole, so the closed file takes them");
}

#[test]
fn no_document_is_written_under_a_backups_name() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, _) = GRAMMAR.open_copy(dir.path());
    let backup = save_a_move(&mut session, 2, 12.5);
    let new = dir.path().join("new.txt.bak-20261208-204000");
    let mut opened = Session::open(&backup).expect("open the backup itself");
    let before = contents(dir.path());

    for refused in [
        session.save_as(&backup),
        session.save_as(&new),
        session.save_copy_with(&backup, |_| {}),
        export::write_scenario(&backup, &GRAMMAR.bytes()),
        opened.save_to(None),
    ] {
        assert!(
            matches!(refused, Err(document::Error::BackupName { .. })),
            "{refused:?}"
        );
    }
    assert_eq!(contents(dir.path()), before);
    session
        .save_as(dir.path().join("new.txt.bak-old.txt"))
        .expect("a name that only looks like one");
}
