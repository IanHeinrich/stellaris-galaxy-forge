//! The backups beside a saved file, through the commands that list them and put one back: what
//! each save records of them, and what a restore leaves of the file, the session and the folder.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use sgf_app_lib::events::DOCUMENT_CHANGED_EVENT;
use sgf_app_lib::state::backups::BackupRecords;
use sgf_app_lib::views::Restored;
use sgf_core::backup::{BACKUP_CAP, BackupCause, BackupHolds, BackupMark, BackupRow};
use sgf_core::views::{EditResult, ErrorKind, ExportResult, OpenResult, SaveReply, SgfError};
use tauri::test::MockRuntime;
use tauri::{Listener, Manager, WebviewWindow};
use tempfile::TempDir;

use crate::common::{SAMPLE, SCENARIO, invoke, open, webview};

/// Longer than the watcher's debounce, so a change it would report has been reported.
const SETTLE: Duration = Duration::from_millis(1500);

/// The app with a copy of the sample save open in a folder of its own, and its records beside
/// that folder.
struct Opened {
    w: WebviewWindow<MockRuntime>,
    path: PathBuf,
    dir: TempDir,
}

impl Opened {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let saves = dir.path().join("saves");
        std::fs::create_dir(&saves).expect("the save folder");
        let path = saves.join("2206.11.16.sav");
        std::fs::copy(SAMPLE, &path).expect("copy the sample");
        let w = webview();
        w.app_handle()
            .state::<BackupRecords>()
            .keep_in(dir.path().join("data/backup-records.json"));
        open(&w, &path);
        Self { w, path, dir }
    }

    /// Move system 0 to `x`, unsaved.
    fn edit(&self, x: f64) -> EditResult {
        let op = json!({ "type": "MoveSystem", "system": 0, "x": x, "y": 60.0 });
        invoke(&self.w, "apply_op", json!({ "op": op })).expect("move system 0")
    }

    /// Move system 0 to `x` and save in place; the backup that made.
    fn save(&self, x: f64) -> String {
        self.edit(x);
        self.write("save", json!({ "force": false, "acceptMismatches": false }))
            .expect("a backup")
    }

    /// Write with `command`; the backup that made.
    fn write(&self, command: &str, args: Value) -> Option<String> {
        match invoke(&self.w, command, args).expect("an answer") {
            SaveReply::Saved(result) => result.backup_path,
            reply => panic!("{reply:?}"),
        }
    }

    /// A copy of `sample` beside the open save.
    fn beside(&self, sample: &str, name: &str) -> PathBuf {
        let path = self.path.with_file_name(name);
        std::fs::copy(sample, &path).expect("copy a sample");
        path
    }

    fn backups(&self, path: &Path) -> Vec<BackupRow> {
        invoke(&self.w, "list_backups", json!({ "path": path })).expect("the backups")
    }

    /// The causes of the backups of the file at `path`, newest first.
    fn causes(&self, path: &Path) -> Vec<Option<BackupCause>> {
        let rows = self.backups(path).into_iter();
        rows.map(|row| row.record.map(|record| record.cause))
            .collect()
    }

    fn restore(&self, path: &Path, backup: &str, discard: bool) -> Result<Restored, SgfError> {
        let args = json!({ "path": path, "backup": backup, "discard": discard });
        invoke(&self.w, "restore_backup", args)
    }

    fn keep(&self, backup: &str, keep: bool) -> Result<String, SgfError> {
        let args = json!({ "backup": backup, "keep": keep });
        invoke(&self.w, "keep_backup", args)
    }

    fn copy(&self, path: &Path, backup: &str) -> Result<OpenResult, SgfError> {
        let args = json!({ "path": path, "backup": backup });
        invoke(&self.w, "open_backup_copy", args)
    }

    /// Every file in the save folder with its bytes, by name.
    fn folder(&self) -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<_> = std::fs::read_dir(self.path.parent().unwrap())
            .expect("the save folder")
            .map(|entry| {
                let path = entry.expect("an entry").path();
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                (name, bytes(&path))
            })
            .collect();
        files.sort();
        files
    }

    /// Where system 0 of the open document stands.
    fn x(&self) -> f64 {
        let system: Value = invoke(&self.w, "get_system", json!({ "id": 0 })).expect("system 0");
        system["system"]["x"].as_f64().expect("its x")
    }
}

fn bytes(path: impl AsRef<Path>) -> Vec<u8> {
    std::fs::read(path).expect("the file reads")
}

fn x_of(opened: &OpenResult) -> f64 {
    let system = opened.galaxy.systems.iter().find(|s| s.id == 0);
    system.expect("system 0").x
}

#[test]
fn an_unsaved_edit_is_never_lost_to_a_restore_unless_told_to_discard_it() {
    let app = Opened::new();
    app.save(-150.0);
    app.edit(-151.0);
    let before = app.folder();
    let backup = app.backups(&app.path).remove(0).path;

    let refused = app.restore(&app.path, &backup, false).unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Op);
    assert_eq!(refused.message.key, "errors.app.unsaved_changes");
    assert!(app.folder() == before, "nothing was written");
    assert_eq!(app.x(), -151.0, "the edit is still there");

    let restored = app.restore(&app.path, &backup, true).expect("discard it");
    assert!(restored.written);
    assert!(bytes(&app.path) == bytes(SAMPLE));
}

#[test]
fn a_backup_damaged_or_gone_since_it_was_listed_changes_nothing() {
    let app = Opened::new();
    app.save(-150.0);
    app.save(-151.0);
    let [newest, original] = app.backups(&app.path).try_into().expect("two backups");

    let whole = bytes(&newest.path);
    std::fs::write(&newest.path, &whole[..whole.len() / 2]).unwrap();
    std::fs::remove_file(&original.path).unwrap();
    let before = app.folder();
    let damaged = app.restore(&app.path, &newest.path, false).unwrap_err();
    assert_eq!(damaged.kind, ErrorKind::Io);
    assert_eq!(damaged.message.key, "errors.document.backup_unreadable");
    let gone = app.restore(&app.path, &original.path, false).unwrap_err();
    assert_eq!(gone.kind, ErrorKind::NotFound);

    assert!(app.folder() == before, "nothing was written");
    assert_eq!(app.x(), -151.0, "the document stays open as it was");
    let [left] = app.backups(&app.path).try_into().expect("one backup");
    assert_eq!(left.path, newest.path);
    assert_eq!(left.holds, BackupHolds::Unreadable);
}

#[test]
fn restoring_the_open_file_reads_it_again_and_is_not_reported_as_a_change_on_disk() {
    let app = Opened::new();
    app.save(-150.0);
    let edited = bytes(&app.path);
    let original = app.backups(&app.path).remove(0);
    let heard = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&heard);
    app.w
        .app_handle()
        .listen_any(DOCUMENT_CHANGED_EVENT, move |event| {
            sink.lock().unwrap().push(event.payload().to_owned());
        });

    let restored = app
        .restore(&app.path, &original.path, false)
        .expect("restore");
    assert!(restored.written);
    let opened = restored.opened.expect("the open document, read again");
    assert_eq!(opened.path.as_deref(), app.path.to_str());
    assert_eq!(x_of(&opened), app.x());
    assert_ne!(
        app.x(),
        -150.0,
        "the edit went with the file it was saved in"
    );
    assert!(bytes(&app.path) == bytes(SAMPLE));
    let undone: Option<EditResult> = invoke(&app.w, "undo", json!({})).expect("undo");
    assert_eq!(undone, None, "the history starts again");

    std::thread::sleep(SETTLE);
    assert_eq!(*heard.lock().unwrap(), [""; 0]);
    let on_disk: Option<Value> =
        invoke(&app.w, "check_document_on_disk", json!({})).expect("check the file");
    assert_eq!(on_disk, None);

    let rows = app.backups(&app.path);
    let record = rows[0].record.as_ref().expect("a record of the restore");
    let replaced = original.replaced.clone();
    assert_eq!(record.cause, BackupCause::Restore { replaced });
    let undo = app.restore(&app.path, &rows[0].path, false);
    assert!(undo.expect("undo the restore").written);
    assert!(bytes(&app.path) == edited);
    assert_eq!(app.x(), -150.0);
}

#[test]
fn a_backup_the_file_already_matches_writes_nothing() {
    let app = Opened::new();
    app.save(-150.0);
    let original = app.backups(&app.path).remove(0).path;
    app.restore(&app.path, &original, false).expect("restore");
    let before = app.folder();

    let again = app.restore(&app.path, &original, false).expect("again");
    assert!(!again.written);
    assert!(again.opened.is_some());
    assert!(app.folder() == before);
}

#[test]
fn restoring_another_file_leaves_the_open_document_and_its_edits() {
    let app = Opened::new();
    app.save(-150.0);
    let original = app.backups(&app.path).remove(0).path;
    let other = app.beside(SCENARIO, "another.txt");
    open(&app.w, &other);
    let rename = json!({ "type": "RenameSystem", "system": 2, "name": "Kel" });
    invoke::<EditResult>(&app.w, "apply_op", json!({ "op": rename })).expect("an edit");

    let restored = app.restore(&app.path, &original, false).expect("restore");
    assert!(restored.written);
    assert_eq!(restored.opened, None);
    assert!(bytes(&app.path) == bytes(SAMPLE));
    assert!(bytes(&other) == bytes(SCENARIO));
    let undone: Option<EditResult> = invoke(&app.w, "undo", json!({})).expect("undo");
    assert!(undone.is_some(), "the open document kept its edit");
    assert!(matches!(
        app.causes(&app.path)[..],
        [Some(BackupCause::Restore { .. }), Some(BackupCause::Edits)]
    ));
}

#[test]
fn every_write_over_a_file_is_recorded_with_why_and_what_it_changed() {
    let app = Opened::new();
    let moved = app.edit(-150.0).entry.description;
    app.write("save", json!({ "force": false, "acceptMismatches": false }));
    let [saved] = app.backups(&app.path).try_into().expect("one backup");
    assert_eq!(saved.mark, Some(BackupMark::Original));
    let record = saved.record.expect("its record");
    assert_eq!(record.cause, BackupCause::Edits);
    assert_eq!(record.changes, [moved]);

    let copy = app.beside(SAMPLE, "copy.sav");
    app.edit(-151.0);
    invoke::<Value>(&app.w, "save_copy", json!({ "path": copy })).expect("a copy");
    let scenario = app.beside(SCENARIO, "exported.txt");
    invoke::<ExportResult>(&app.w, "export_scenario", json!({ "path": scenario }))
        .expect("an export");
    let elsewhere = app.beside(SAMPLE, "elsewhere.sav");
    let args = json!({ "path": elsewhere, "force": false, "acceptMismatches": false });
    app.write("save_as", args);

    let from = |name: Option<&str>| {
        let from = name.map(str::to_owned);
        [Some(BackupCause::SaveAs { from })]
    };
    assert_eq!(app.causes(&copy), from(Some("2206.11.16.sav")));
    assert_eq!(app.causes(&scenario), from(None));
    assert_eq!(app.causes(&elsewhere), from(Some("2206.11.16.sav")));
    assert_eq!(
        app.backups(&scenario)[0].holds,
        BackupHolds::Scenario,
        "what was there before the export"
    );
    let names = app.folder().into_iter().map(|(name, _)| name);
    assert!(
        names.into_iter().all(|name| !name.contains("records")),
        "the records stay out of the save folder"
    );
    assert!(app.dir.path().join("data/backup-records.json").is_file());
}

#[test]
fn a_backup_kept_as_soon_as_it_is_made_takes_its_record_along_and_back() {
    let app = Opened::new();
    app.save(-150.0);
    app.save(-151.0);
    let recorded = |app: &Opened| {
        let rows = app.backups(&app.path).into_iter();
        rows.map(|row| (row.kept, row.record.expect("its record").changes))
            .collect::<Vec<_>>()
    };
    let as_saved = recorded(&app);
    assert_ne!(as_saved[0].1, as_saved[1].1);

    // Its record is still queued as the backup is renamed.
    let newest = app.save(-152.0);
    let kept = app.keep(&newest, true).expect("keep");
    let rows = app.backups(&app.path);
    assert_eq!(rows[0].path, kept);
    assert!(rows[0].kept && !Path::new(&newest).exists());
    assert_eq!(recorded(&app)[1..], as_saved);
    let changes = recorded(&app)[0].1.clone();

    let back = app.keep(&kept, false).expect("let go");
    assert_eq!(back, newest);
    assert_eq!(recorded(&app)[0], (false, changes));
}

#[test]
fn a_backup_that_cannot_be_kept_says_why_and_nothing_is_renamed() {
    let app = Opened::new();
    app.save(-150.0);
    let backup = app.backups(&app.path).remove(0).path;
    std::fs::write(format!("{backup}-kept"), "another").unwrap();
    let before = app.folder();
    let gone = backup.replace(".bak-20", ".bak-19");

    let own = app.path.to_str().unwrap();
    for (path, kind, key) in [
        (
            backup.as_str(),
            ErrorKind::Io,
            "errors.document.backup_name_taken",
        ),
        (own, ErrorKind::Io, "errors.document.no_backup"),
        (&gone, ErrorKind::NotFound, "errors.archive.io"),
    ] {
        let refused = app.keep(path, true).unwrap_err();
        assert_eq!((refused.kind, &*refused.message.key), (kind, key));
    }
    assert!(app.folder() == before);
}

/// What the app waits for as it exits and before an update installs.
#[test]
fn flushing_waits_until_the_last_save_is_in_the_records_file() {
    let app = Opened::new();
    app.save(-150.0);
    let state = app.w.app_handle().state::<BackupRecords>();
    let records = state.flushed().expect("the records file");
    let mut file: Value = serde_json::from_slice(&bytes(&records)).expect("records");
    let mut others = vec![file["records"][0].clone(); 900];
    for (i, other) in others.iter_mut().enumerate() {
        other["backup"] = format!("C:/gone/{i}.sav.bak-20260101-000000").into();
    }
    file["records"] = others.into();
    std::fs::write(&records, file.to_string()).expect("a file slow to write again");

    app.save(-151.0);
    app.save(-152.0);
    state.flushed();

    let written = String::from_utf8(bytes(&records)).expect("text");
    let newest = app.backups(&app.path).remove(0);
    assert!(written.contains(&format!("{}\"", newest.file_name)));
}

#[test]
fn a_save_whose_record_cannot_be_kept_still_saves_and_its_backup_still_restores() {
    let app = Opened::new();
    let taken = app.dir.path().join("taken");
    std::fs::write(&taken, "a file, not a folder").unwrap();
    let records = taken.join("backup-records.json");
    app.w.app_handle().state::<BackupRecords>().keep_in(records);
    app.save(-150.0);

    let [row] = app.backups(&app.path).try_into().expect("one backup");
    assert_eq!(row.record, None);
    let restored = app.restore(&app.path, &row.path, false).expect("restore");
    assert!(restored.written);
}

#[test]
fn a_copy_of_a_backup_leaves_every_file_alone_until_it_is_saved_as_one() {
    let app = Opened::new();
    app.save(-150.0);
    let original = app.backups(&app.path).remove(0).path;
    let before = app.folder();

    let opened = app.copy(&app.path, &original).expect("open a copy");
    assert_eq!((opened.path.as_deref(), opened.cloud), (None, false));
    assert_eq!(x_of(&opened), app.x());
    assert_ne!(app.x(), -150.0);
    // The document it replaced is watched no longer.
    std::fs::write(&app.path, "written by something else").unwrap();
    std::fs::write(&app.path, &before[0].1).unwrap();
    let on_disk: Option<Value> =
        invoke(&app.w, "check_document_on_disk", json!({})).expect("check the file");
    assert_eq!(on_disk, None);

    let consent = json!({ "force": false, "acceptMismatches": false });
    let refused = invoke::<SaveReply>(&app.w, "save", consent).unwrap_err();
    assert_eq!(refused.message.key, "errors.document.no_path");
    assert!(app.edit(-120.0).dirty);
    let undone: Option<EditResult> = invoke(&app.w, "undo", json!({})).expect("undo");
    assert!(!undone.expect("the edit").dirty);
    app.edit(-120.0);
    let onto = |path: &str| {
        let args = json!({ "path": path, "force": false, "acceptMismatches": false });
        invoke::<SaveReply>(&app.w, "save_as", args)
    };
    for taken in [original.clone(), format!("{original}-kept")] {
        let refused = onto(&taken).unwrap_err();
        assert_eq!(refused.message.key, "errors.document.backup_name");
    }
    assert!(app.folder() == before);

    let to = app.path.with_file_name("2206.11.16 restored.sav");
    let saved = onto(to.to_str().unwrap()).expect("save the copy");
    assert!(matches!(saved, SaveReply::Saved(result) if result.backup_path.is_none()));
    assert_eq!(app.folder().len(), before.len() + 1);
    app.save(-110.0);
    assert_eq!(app.causes(&to), [Some(BackupCause::Edits)]);
    assert!(bytes(&original) == bytes(SAMPLE));
}

#[test]
fn the_backup_of_the_open_copy_is_restored_under_the_name_it_has_by_then() {
    let app = Opened::new();
    app.save(-150.0);
    let original = app.backups(&app.path).remove(0).path;
    app.copy(&app.path, &original).expect("open a copy");
    let kept = app.keep(&original, true).expect("keep");
    std::fs::remove_file(&app.path).unwrap();

    let restored = app.restore(&app.path, &original, false).expect("restore");
    assert!(restored.written);
    assert_eq!(restored.opened, None, "the copy is not that file");
    assert!(bytes(&app.path) == bytes(SAMPLE));

    std::fs::remove_file(&kept).unwrap();
    let gone = app.restore(&app.path, &original, false).unwrap_err();
    assert_eq!(gone.kind, ErrorKind::NotFound);
    assert!(app.x() != -150.0, "the copy is still open");
}

#[test]
fn a_save_in_place_or_over_the_file_leaves_the_backup_about_to_be_opened() {
    for as_named in [false, true] {
        let app = Opened::new();
        let path = app.beside(SCENARIO, "map.txt");
        // The third is a second after the one before it, so the first to go when room is made.
        let backups = [
            (1, 0),
            (5, 0),
            (5, 1),
            (8, 0),
            (11, 0),
            (14, 0),
            (17, 0),
            (20, 0),
        ];
        let backups = backups.map(|(day, second)| {
            let name = format!("map.txt.bak-202601{day:02}-00000{second}");
            let backup = path.with_file_name(name);
            std::fs::copy(SCENARIO, &backup).unwrap();
            backup.to_string_lossy().into_owned()
        });
        assert_eq!(backups.len(), BACKUP_CAP);
        open(&app.w, &path);
        let op = json!({ "type": "MoveSystem", "system": 1, "x": 5.0, "y": 60.0 });
        let _: EditResult = invoke(&app.w, "apply_op", json!({ "op": op })).expect("move system 1");

        let mut args = json!({ "force": false, "acceptMismatches": false, "spare": backups[2] });
        let command = if as_named { "save_as" } else { "save" };
        if as_named {
            args["path"] = json!(path);
        }
        app.write(command, args).expect("a backup");

        assert_eq!(app.backups(&path).len(), BACKUP_CAP, "another made room");
        app.copy(&path, &backups[2]).expect("open a copy");
    }
}

#[test]
fn restoring_another_backup_leaves_the_one_the_open_copy_came_from() {
    let app = Opened::new();
    let path = app.beside(SCENARIO, "map.txt");
    let backup = |day: usize, second: usize| {
        let name = format!("map.txt.bak-202601{day:02}-00000{second}");
        let backup = path.with_file_name(name);
        let text = [bytes(SCENARIO), format!("# {day} {second}\n").into_bytes()].concat();
        std::fs::write(&backup, text).unwrap();
        backup.to_string_lossy().into_owned()
    };
    backup(1, 0);
    backup(5, 0);
    // A second after the one before it, so the first to go when room is made.
    let copied = backup(5, 1);
    let others = [8, 11, 14, 17, 20].map(|day| backup(day, 0));
    assert_eq!(app.backups(&path).len(), BACKUP_CAP);
    app.copy(&path, &copied).expect("open a copy");

    let restored = app.restore(&path, &others[2], false).expect("restore");

    assert!(restored.written);
    assert_eq!(app.backups(&path).len(), BACKUP_CAP, "another made room");
    assert!(Path::new(&copied).exists());
    app.restore(&path, &copied, false)
        .expect("restore the copy's own");
}

#[test]
fn a_backup_that_cannot_be_opened_leaves_the_open_document() {
    let app = Opened::new();
    app.save(-150.0);
    let backup = app.backups(&app.path).remove(0).path;
    let whole = bytes(&backup);
    std::fs::write(&backup, &whole[..whole.len() / 2]).unwrap();
    app.edit(-151.0);

    let damaged = app.copy(&app.path, &backup).unwrap_err();
    assert_eq!(damaged.message.key, "errors.document.backup_unreadable");
    assert_eq!(app.x(), -151.0);
}
