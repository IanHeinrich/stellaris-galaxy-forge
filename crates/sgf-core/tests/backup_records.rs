//! What a save changed since the last, and the records of it kept against the backups.
use std::path::{Path, PathBuf};

use sgf_core::backup::{self, BackupCause, BackupMark, BackupRecord, Unrecorded};
use sgf_core::document::SaveOutcome;
use sgf_core::ops::Op;
use sgf_core::session::{SaveConsent, Session};

use crate::common::files_in;
use crate::common::fixture::GRAMMAR;

const FORCE: SaveConsent = SaveConsent {
    force: true,
    mismatches: false,
};

/// Rename system 2 to `name`, which is described as `Renamed … to <name>`.
fn rename(session: &mut Session, name: &str) {
    let name = name.to_owned();
    session
        .apply(Op::RenameSystem { system: 2, name })
        .expect("rename");
}

/// The changes of a save in place, each cut to the name it gives.
fn saved(session: &mut Session) -> Vec<String> {
    changes(&session.save_to(None).expect("save"))
}

fn changes(outcome: &SaveOutcome) -> Vec<String> {
    let short = |change: String| {
        let name = change.rsplit(' ').next().unwrap().to_owned();
        match change.starts_with("Undid: Renamed ") {
            true => format!("undid {name}"),
            false => name,
        }
    };
    let changes = outcome.changes.iter();
    changes.map(|change| short(change.to_string())).collect()
}

#[test]
fn a_save_carries_the_edits_since_the_last_one() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, _) = GRAMMAR.open_copy(dir.path());
    for name in ["Kel", "Vega", "Sol"] {
        rename(&mut session, name);
    }
    let descriptions: Vec<_> = session
        .history()
        .undo
        .into_iter()
        .map(|entry| entry.description)
        .collect();
    assert_eq!(session.save_to(None).unwrap().changes, descriptions);
    assert_eq!(saved(&mut session), [""; 0], "the last save has them");

    rename(&mut session, "Tau");
    session.undo().unwrap();
    assert!(!session.is_dirty());
    assert_eq!(saved(&mut session), [""; 0], "an edit taken back is none");

    session.undo().unwrap();
    session.undo().unwrap();
    assert!(session.is_dirty());
    session.redo().unwrap();
    rename(&mut session, "Rho");
    assert_eq!(saved(&mut session), ["undid Sol", "Rho"]);
}

#[test]
fn an_undo_past_the_save_is_a_change_until_it_is_redone() {
    let dir = tempfile::tempdir().unwrap();
    let (mut session, path) = GRAMMAR.open_copy(dir.path());
    rename(&mut session, "Kel");
    rename(&mut session, "Vega");
    saved(&mut session);

    // Vega is lost for good to Sol, and Kel is undone and put back under it.
    session.undo().unwrap();
    rename(&mut session, "Sol");
    session.undo().unwrap();
    session.undo().unwrap();
    session.redo().unwrap();
    session.redo().unwrap();
    assert!(session.is_dirty());
    let copy = dir.path().join("copy.txt");
    let copied = session.save_copy_with(&copy, |_| {}).expect("a copy");
    assert_eq!(changes(&copied), ["undid Vega", "Sol"]);
    assert_eq!(
        saved(&mut session),
        ["undid Vega", "Sol"],
        "a copy is no save"
    );

    session.undo().unwrap();
    session.undo().unwrap();
    let mut reloaded = Session::open(&path).expect("reload");
    assert_eq!(saved(&mut reloaded), [""; 0]);
    assert_eq!(saved(&mut session), ["undid Sol", "undid Kel"]);

    rename(&mut session, "Tau");
    let backup = PathBuf::from(&backup::list(&path, None)[0].path);
    session.restore(&backup, true, |_| {}).expect("restore");
    assert_eq!(saved(&mut session), [""; 0], "a restore starts again");
}

/// A scenario open in `saves` under a temporary folder, and where its records go, beside it.
struct Recorded {
    dir: tempfile::TempDir,
    session: Session,
    path: PathBuf,
    records: PathBuf,
}

impl Recorded {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let saves = dir.path().join("saves");
        std::fs::create_dir(&saves).unwrap();
        let (session, path) = GRAMMAR.open_copy(&saves);
        let records = dir.path().join("data/backup-records.json");
        Self {
            dir,
            session,
            path,
            records,
        }
    }

    fn record(&self, outcome: &SaveOutcome) {
        backup::record(&self.records, outcome).expect("record");
    }

    /// Rename a system, save in place and record it; the backup that made.
    fn save(&mut self, name: &str) -> PathBuf {
        rename(&mut self.session, name);
        let outcome = self.session.save_to(None).expect("save");
        self.record(&outcome);
        outcome.backup.expect("a backup")
    }

    /// Each backup's record, newest first.
    fn listed(&self) -> Vec<Option<BackupRecord>> {
        let rows = backup::list(&self.path, Some(&self.records));
        rows.into_iter().map(|row| row.record).collect()
    }

    fn causes(&self) -> Vec<Option<BackupCause>> {
        let records = self.listed().into_iter();
        records.map(|record| Some(record?.cause)).collect()
    }

    fn names(&self, backup: &Path) -> bool {
        let name = backup.file_name().unwrap().to_str().unwrap();
        self.text().contains(&format!("{name}\""))
    }

    /// How many records the file holds.
    fn count(&self) -> usize {
        self.text().matches(".bak-").count()
    }

    fn text(&self) -> String {
        std::fs::read_to_string(&self.records).unwrap()
    }
}

#[test]
fn each_backup_lists_with_why_it_was_made_and_the_save_folder_holds_no_record() {
    let mut on = Recorded::new();
    let first = on.save("Kel");
    let replaced = backup::list(&on.path, None)[0].replaced.clone();
    std::fs::write(&on.path, [GRAMMAR.bytes(), b"\n".to_vec()].concat()).unwrap();
    rename(&mut on.session, "Vega");
    let forced = on.session.save_to_with(None, FORCE, |_| {}).expect("force");
    on.record(&forced);
    let (mut other, _) = GRAMMAR.open_copy(on.dir.path());
    rename(&mut other, "Sol");
    on.record(&other.save_as(&on.path).expect("save as"));
    let restored = backup::restore(&on.path, &first, |_| {}).expect("restore");
    on.record(&restored);

    assert_eq!(
        on.causes(),
        [
            BackupCause::Restore { replaced },
            BackupCause::SaveAs {
                from: Some("scenario_grammar.txt".to_owned())
            },
            BackupCause::Overwrite,
            BackupCause::Edits,
        ]
        .map(Some)
    );
    let listed = on.listed();
    let saved_as = listed[1].as_ref().unwrap();
    assert_eq!(saved_as.changes.len(), 1);
    assert!(
        saved_as.changes[0].to_string().ends_with("to Sol"),
        "{:?}",
        saved_as.changes
    );
    let saves = files_in(on.path.parent().unwrap(), "");
    assert_eq!(saves.len(), 5, "the file and its backups: {saves:?}");
    assert_eq!(files_in(&on.dir.path().join("data"), "").len(), 1);
}

#[test]
fn a_record_goes_with_its_backup_and_never_to_another_file_of_its_name() {
    let mut on = Recorded::new();
    let [first, second, third] = ["Kel", "Vega", "Tau"].map(|name| on.save(name));
    std::fs::remove_file(&first).unwrap();
    std::fs::write(&second, b"another file").unwrap();
    assert!(on.names(&first) && on.names(&second));

    let causes = on.causes();

    assert_eq!(causes, [Some(BackupCause::Edits), None]);
    assert!(!on.names(&first) && !on.names(&second));

    std::fs::remove_file(&third).unwrap();
    on.save("Sol");
    assert_eq!(on.count(), 1, "a save drops them too");
}

/// The name each backup's save gave system 2, newest first; none without a record.
fn given(on: &Recorded) -> Vec<Option<String>> {
    let name = |record: BackupRecord| {
        let change = record.changes[0].to_string();
        change.rsplit(' ').next().unwrap().to_owned()
    };
    on.listed().into_iter().map(|r| r.map(name)).collect()
}

fn some(names: &[&str]) -> Vec<Option<String>> {
    names.iter().map(|name| Some((*name).to_owned())).collect()
}

#[test]
fn a_record_follows_its_backup_when_it_is_kept_and_when_it_is_let_go() {
    let mut on = Recorded::new();
    let [first, second, _] = ["Kel", "Vega", "Tau"].map(|name| on.save(name));

    let kept = backup::keep(&second, true).expect("keep");
    assert_eq!(given(&on), some(&["Tau", "Vega", "Kel"]));
    assert!(on.names(&kept) && !on.names(&second));

    let back = backup::keep(&kept, false).expect("let go");
    on.save("Sol");
    assert!(on.names(&back) && !on.names(&kept), "a save moves it too");
    assert_eq!(given(&on), some(&["Sol", "Tau", "Vega", "Kel"]));

    backup::keep(&second, true).expect("keep");
    std::fs::remove_file(&first).unwrap();
    let oldest = backup::list(&on.path, Some(&on.records)).pop().unwrap();
    assert!(oldest.kept);
    assert_eq!(oldest.mark, Some(BackupMark::Earliest));
}

#[test]
fn a_record_still_to_be_written_when_its_backup_is_kept_goes_to_the_new_name() {
    let mut on = Recorded::new();
    on.save("Kel");
    rename(&mut on.session, "Vega");
    let outcome = on.session.save_to(None).expect("save");
    let queued = Unrecorded::of(&outcome).expect("its record");
    let made = outcome.backup.unwrap();

    let kept = backup::keep(&made, true).expect("keep");
    queued.write(&on.records).expect("record");

    assert!(on.names(&kept) && !on.names(&made));
    assert_eq!(given(&on), some(&["Vega", "Kel"]));
}

/// Two backups of one stamp, one of them kept, as a copy made by hand can leave.
#[test]
fn a_kept_backup_and_one_of_the_same_stamp_each_have_their_own_record() {
    let mut on = Recorded::new();
    // All but the original are of one length, so only its name tells the twin from the other.
    // The twin is the older, because the newer of two records of one backup is the one listed.
    let [_, older, newer] = ["Sol", "Kel", "Tau"].map(|name| on.save(name));
    let twin = PathBuf::from(format!("{}-kept", newer.display()));
    std::fs::rename(&older, &twin).unwrap();
    let name = |path: &Path| path.file_name().unwrap().to_str().unwrap().to_owned();
    let text = on.text().replace(
        &format!("{}\"", name(&older)),
        &format!("{}\"", name(&twin)),
    );
    std::fs::write(&on.records, text).unwrap();
    assert_eq!(given(&on), some(&["Kel", "Tau", "Sol"]));

    std::fs::remove_file(&newer).unwrap();
    assert_eq!(
        given(&on),
        some(&["Kel", "Sol"]),
        "it takes no other's place"
    );

    std::fs::write(&newer, b"another file").unwrap();
    std::fs::remove_file(&twin).unwrap();
    assert_eq!(given(&on)[0], None, "one of another length is another file");
}

#[test]
fn records_follow_the_backups_pruning_keeps() {
    let mut on = Recorded::new();
    for i in 0..12 {
        on.save(&format!("Kel{i}"));
    }

    let listed = on.listed();

    assert_eq!(listed.len(), 8);
    assert!(listed.iter().all(Option::is_some), "{listed:?}");
    assert_eq!(on.count(), 8);
}

#[test]
fn the_earliest_backup_is_the_original_unless_its_record_says_older_ones_went() {
    let mut on = Recorded::new();
    let first = on.save("Kel");
    let second = on.save("Vega");
    let mark = |on: &Recorded, records| backup::list(&on.path, records).pop().unwrap().mark;
    assert_eq!(mark(&on, Some(&on.records)), Some(BackupMark::Original));

    std::fs::remove_file(&first).unwrap();

    assert_eq!(mark(&on, Some(&on.records)), Some(BackupMark::Earliest));
    assert_eq!(mark(&on, None), Some(BackupMark::Original), "no record");
    assert_eq!(
        backup::list(&on.path, None)[0].path,
        second.to_string_lossy()
    );
}

#[test]
fn a_record_written_after_a_later_save_still_says_its_backup_was_the_first() {
    let mut on = Recorded::new();
    let [first, second] = ["Kel", "Vega"].map(|name| {
        rename(&mut on.session, name);
        let outcome = on.session.save_to(None).expect("save");
        Unrecorded::of(&outcome).expect("its record")
    });
    for record in [first, second] {
        record.write(&on.records).expect("record");
    }

    assert_eq!(
        on.causes(),
        [Some(BackupCause::Edits), Some(BackupCause::Edits)]
    );
    let mark = || backup::list(&on.path, Some(&on.records)).pop().unwrap();
    assert_eq!(mark().mark, Some(BackupMark::Original));
    std::fs::remove_file(mark().path).unwrap();
    assert_eq!(mark().mark, Some(BackupMark::Earliest));
}

#[test]
fn a_long_list_of_changes_is_cut_and_counted() {
    let mut on = Recorded::new();
    for i in 0..204 {
        rename(&mut on.session, &format!("Kel{i}"));
    }
    on.save("Sol");

    let record = on.listed().remove(0).expect("a record");

    assert_eq!((record.changes.len(), record.more), (200, 5));
    assert!(record.changes[0].to_string().ends_with("to Kel0"));
}

#[test]
fn a_damaged_record_file_holds_none_and_the_next_save_starts_it_again() {
    let mut on = Recorded::new();
    on.save("Kel");
    for damaged in [&b"{\"records\":[{\"back"[..], b"", b"\xff\x00", b"[]"] {
        std::fs::write(&on.records, damaged).unwrap();
        assert!(on.causes().iter().all(Option::is_none));
        on.save("Vega");
        on.save("Kel");
        assert_eq!(on.causes()[0], Some(BackupCause::Edits));
    }
}

#[test]
fn a_record_a_later_version_wrote_is_passed_over() {
    let mut on = Recorded::new();
    on.save("Kel");
    on.save("Vega");
    let later = on
        .text()
        .replacen("\"kind\":\"edits\"", "\"kind\":\"merged\"", 1);
    std::fs::write(&on.records, later).unwrap();

    assert_eq!(on.causes(), [Some(BackupCause::Edits), None]);
}

#[test]
fn records_that_cannot_be_kept_stop_neither_a_save_nor_a_restore() {
    let mut on = Recorded::new();
    std::fs::create_dir_all(&on.records).unwrap();
    rename(&mut on.session, "Kel");
    let saved = on.session.save_to(None).expect("save");
    let backup = saved.backup.clone().expect("a backup");

    assert!(backup::record(&on.records, &saved).is_err());

    assert_eq!(on.causes(), [None]);
    backup::restore(&on.path, &backup, |_| {}).expect("restore");
    assert_eq!(std::fs::read(&on.path).unwrap(), GRAMMAR.bytes());
}

#[test]
fn the_oldest_records_go_first_once_there_are_a_thousand() {
    let mut on = Recorded::new();
    on.save("Kel");
    let mut file: serde_json::Value = serde_json::from_str(&on.text()).unwrap();
    let mut others = file["records"].as_array().unwrap().clone();
    others.resize(1_000, others[0].clone());
    for (i, other) in others.iter_mut().enumerate() {
        other["backup"] = format!("C:/gone/{i}.sav.bak-20260101-000000").into();
    }
    file["records"] = others.into();
    std::fs::write(&on.records, file.to_string()).unwrap();

    let made = on.save("Vega");

    let text = on.text();
    assert_eq!(on.count(), 1_000);
    assert!(on.names(&made));
    assert!(!text.contains("gone/0.sav") && text.contains("gone/1.sav"));
}
