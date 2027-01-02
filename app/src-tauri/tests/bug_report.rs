//! The log of a run, the report made from it, and what is left of a run that crashed.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sgf_app_lib::commands::{close_for, new_issue_url, with_open_mut};
use sgf_app_lib::events::{CRASHED_EVENT, PROGRESS_EVENT};
use sgf_app_lib::log::{KEPT_FILES, Log, MAX_FILE, catch_panics, note, start_in};
use sgf_core::archive;
use sgf_core::message::Message;
use sgf_core::views::{EditResult, ErrorKind, OpenResult, SaveReply, SaveResult, SgfError};
use tauri::test::MockRuntime;
use tauri::{Listener, Manager, WebviewWindow};
use tempfile::TempDir;

use crate::common::{SAMPLE, SAMPLE_45, SCENARIO, hand_written, invoke, kind, open, webview};

const PLAYER: &str = "Ann Lee";

/// An app of the player `PLAYER`, whose home folder is a temporary one.
struct App {
    w: WebviewWindow<MockRuntime>,
    home: PathBuf,
    logs: PathBuf,
    _dir: TempDir,
}

impl App {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join(PLAYER);
        let logs = home.join("logs");
        std::fs::create_dir_all(&home).unwrap();
        let w = started(&logs, &home);
        Self {
            w,
            home,
            logs,
            _dir: dir,
        }
    }

    /// A copy of `sample` in the home folder, open.
    fn with_open(sample: &str, name: &str) -> (Self, PathBuf) {
        let app = Self::new();
        let path = app.home.join(name);
        std::fs::copy(sample, &path).expect("copy the sample");
        open(&app.w, &path);
        (app, path)
    }

    fn log(&self) -> String {
        let logs = log_files(&self.logs);
        std::fs::read_to_string(logs.last().expect("a log")).expect("the log reads")
    }

    /// The log's entries with `text` in them.
    fn entries(&self, text: &str) -> Vec<String> {
        let log = self.log();
        let found = log.lines().filter(|line| line.contains(text));
        found.map(str::to_owned).collect()
    }

    fn report(&self) -> String {
        report(&self.w)
    }

    fn crash_an_edit(&self) -> SgfError {
        let app = self.w.app_handle().clone();
        let edit = with_open_mut::<_, ()>(app, |mut session| {
            let _ = session.undo();
            panic!("the galaxy fell over")
        });
        tauri::async_runtime::block_on(edit).expect_err("the edit crashed")
    }

    fn edit_crashed(&self) -> bool {
        invoke(&self.w, "edit_crashed", json!({})).expect("an answer")
    }
}

fn started(logs: &Path, home: &Path) -> WebviewWindow<MockRuntime> {
    let w = webview();
    start_in(w.app_handle(), logs.to_owned(), Some(home));
    w
}

fn report(w: &WebviewWindow<MockRuntime>) -> String {
    invoke(w, "bug_report", json!({ "language": "en" })).expect("a report")
}

fn crashed_last_time(w: &WebviewWindow<MockRuntime>) -> bool {
    invoke(w, "crashed_last_time", json!({})).expect("an answer")
}

fn log_files(logs: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(logs).expect("the log folder");
    let mut files: Vec<PathBuf> = files
        .map(|file| file.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "log"))
        .collect();
    files.sort();
    files
}

/// What a run leaves on disk when its process is gone, in a folder of its own.
fn as_left(app: &App) -> PathBuf {
    let left = app.home.join("left");
    std::fs::create_dir_all(&left).unwrap();
    for file in std::fs::read_dir(&app.logs).unwrap() {
        let path = file.unwrap().path();
        // Made new, as a copy would read a file the living run has locked.
        let bytes = std::fs::read(&path).unwrap_or_default();
        std::fs::write(left.join(path.file_name().unwrap()), bytes).unwrap();
    }
    left
}

/// The panic hook is the whole process's, so one test at a time crashes.
fn crashing(app: &App) -> MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    catch_panics(app.w.app_handle());
    turn
}

fn move_system(x: f64) -> Value {
    json!({ "op": { "type": "MoveSystem", "system": 0, "x": x, "y": 60.0 } })
}

#[test]
fn a_user_name_in_a_path_reaches_neither_the_log_nor_the_report() {
    let (app, path) = App::with_open(SCENARIO, "map.txt");
    let install = hand_written(&app.home, &[("common/fx.txt", "")]);
    let user = app.home.join("Stellaris");
    std::fs::create_dir_all(user.join("mod/big")).unwrap();
    let descriptor = "name=\"Big Planets\"\npath=\"mod/big\"\n";
    std::fs::write(user.join("mod/ugc_123.mod"), descriptor).unwrap();
    let playset = r#"{"disabled_dlcs":[],"enabled_mods":["mod/ugc_123.mod"]}"#;
    std::fs::write(user.join("dlc_load.json"), playset).unwrap();
    let load = json!({ "installPath": install, "userDir": user, "mods": true });
    invoke::<Value>(&app.w, "load_game_data", load).expect("load game data");
    let shown = path.display().to_string();
    let forward = shown.replace('\\', "/");
    let mut paths = vec![shown.clone(), forward, shown.replace('\\', "\\\\")];
    if cfg!(windows) {
        paths.push(shown.to_uppercase());
    }
    for (i, path) in paths.iter().enumerate() {
        let text = format!("TypeError {i} at {path}:12");
        invoke::<()>(&app.w, "log_app_error", json!({ "text": text })).unwrap();
        let error = SgfError::new(
            ErrorKind::NotFound,
            Message::new("errors.app.not_a_script").arg("path", path),
        );
        let failure = json!({ "command": "open_script", "error": error });
        invoke::<()>(&app.w, "log_failure", failure).unwrap();
    }
    let missing = app.home.join("gone.sav");
    let failed = invoke::<OpenResult>(&app.w, "open_document", json!({ "path": missing }));
    assert!(failed.unwrap_err().to_string().contains(PLAYER));

    let (log, report) = (app.log(), app.report());
    for text in [&log, &report] {
        assert!(!text.to_lowercase().contains("ann lee"), "{text}");
        assert!(text.contains("TypeError 2 at ~"), "{text}");
        assert!(text.contains("Open gone.sav"), "{text}");
        assert!(text.contains("Big Planets (123)"), "{text}");
    }
    assert_eq!(app.entries("errors.app.not_a_script").len(), paths.len());
}

#[test]
fn the_newest_files_are_kept_and_each_stops_at_the_cap() {
    let dir = tempfile::tempdir().unwrap();
    let logs = dir.path().join("logs");
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join("notes.log"), "mine").unwrap();
    for day in 1..=7 {
        let name = format!("galaxy-forge-2026010{day}-120000-000.log");
        std::fs::write(logs.join(name), "").unwrap();
    }
    let first = started(&logs, dir.path());
    let second = started(&logs, dir.path());
    let files = log_files(&logs);
    assert_eq!(files.len(), KEPT_FILES + 1, "{files:?}");
    assert!(logs.join("notes.log").exists(), "not one of ours");
    assert!(!logs.join("galaxy-forge-20260104-120000-000.log").exists());
    assert!(logs.join("galaxy-forge-20260105-120000-000.log").exists());

    note(first.app_handle(), "from the first");
    note(second.app_handle(), "from the second");
    let holding = |text: &str| {
        let read = |path: &&PathBuf| std::fs::read_to_string(path).unwrap().contains(text);
        files.iter().filter(read).cloned().collect::<Vec<_>>()
    };
    let (of_first, of_second) = (holding("from the first"), holding("from the second"));
    assert_eq!((of_first.len(), of_second.len()), (1, 1));
    assert_ne!(of_first, of_second);

    for i in 0..200 {
        note(first.app_handle(), &format!("{i} {}", "x".repeat(10_000)));
    }
    let text = std::fs::read_to_string(&of_first[0]).unwrap();
    assert!(text.len() <= MAX_FILE && text.len() > MAX_FILE - 20_000);
    assert_eq!(text.matches("The log is full").count(), 1);
    assert!(text.trim_end().ends_with("only a crash is still written."));
}

#[test]
fn every_edit_undo_and_redo_leaves_one_entry_whichever_command_made_it() {
    let (app, _) = App::with_open(SAMPLE_45, "a.sav");
    let edit: EditResult = invoke(&app.w, "apply_op", move_system(-150.0)).expect("move");
    let moved = edit.entry.description.to_string();
    let nebula = json!({ "seed": 1, "x": 0.0, "y": 0.0, "radius": 30.0 });
    let edit: EditResult = invoke(&app.w, "add_nebula", nebula).expect("add a nebula");
    let added = edit.entry.description.to_string();
    invoke::<Value>(&app.w, "undo", json!({})).expect("undo");
    invoke::<Value>(&app.w, "redo", json!({})).expect("redo");
    invoke::<Value>(&app.w, "undo", json!({})).expect("undo");
    // Nothing is left to undo after these two.
    invoke::<Value>(&app.w, "undo", json!({})).expect("undo");
    invoke::<Value>(&app.w, "undo", json!({})).expect("undo");
    invoke::<Value>(&app.w, "get_galaxy", json!({})).expect("read");
    kind(invoke::<EditResult>(
        &app.w,
        "apply_op",
        json!({ "op": { "type": "MoveSystem", "system": 99_999, "x": 1.0, "y": 1.0 } }),
    ));

    let log = app.log();
    let steps: Vec<&str> = log
        .lines()
        .filter_map(|line| line.split_once("Z "))
        .map(|(_, text)| text)
        .filter(|text| ["Edit", "Undo", "Redo"].iter().any(|s| text.starts_with(s)))
        .collect();
    assert_eq!(
        steps,
        [
            format!("Edit: {moved}"),
            format!("Edit: {added}"),
            format!("Undo: {added}"),
            format!("Redo: {added}"),
            format!("Undo: {added}"),
            format!("Undo: {moved}"),
        ]
    );
}

#[test]
fn opening_saving_and_restoring_leave_their_file_and_result() {
    let (app, path) = App::with_open(SCENARIO, "map.txt");
    invoke::<OpenResult>(&app.w, "reload_document", json!({ "discard": true })).expect("reload");
    let moved = json!({ "op": { "type": "MoveSystem", "system": 2, "x": 12.5, "y": -60.25 } });
    invoke::<EditResult>(&app.w, "apply_op", moved).expect("move");
    let consent = json!({ "force": false, "acceptMismatches": true });
    let saved: SaveReply = invoke(&app.w, "save", consent).expect("save");
    let SaveReply::Saved(saved) = saved else {
        panic!("{saved:?}");
    };
    let copy = json!({ "path": app.home.join("copy.txt") });
    invoke::<SaveResult>(&app.w, "save_copy", copy).expect("save a copy");
    let other = app.home.join("other.txt");
    let args = json!({ "path": other, "force": false, "acceptMismatches": true });
    invoke::<SaveReply>(&app.w, "save_as", args).expect("save as");
    open(&app.w, &path);
    let backup = saved.backup_path.expect("a backup");
    let args = json!({ "path": path, "backup": backup, "discard": false });
    invoke::<Value>(&app.w, "restore_backup", args).expect("restore");

    for (what, times) in [
        ("Open map.txt, ", 2),
        ("Reload map.txt, ", 1),
        ("Save map.txt, ", 1),
        ("Save a copy as copy.txt, ", 1),
        ("Save as other.txt, ", 1),
        ("Restore map.txt from map.txt.bak-", 1),
    ] {
        let entries = app.entries(what);
        assert_eq!(entries.len(), times, "{what}: {entries:?}");
        assert!(
            entries.iter().all(|e| e.ends_with(" s: done")),
            "{entries:?}"
        );
    }
    assert!(app.entries("Undo: ").is_empty(), "a restore undoes nothing");
}

#[test]
fn a_file_that_fails_leaves_its_reason_without_the_players_name() {
    let (app, path) = App::with_open(SCENARIO, "map.txt");
    let damaged = app.home.join("cut.sav");
    let cut: [&[u8]; 1] = [b"galaxy={ a=1"];
    archive::write_sav(&damaged, cut.into_iter(), b"").expect("write a cut save");
    invoke::<OpenResult>(&app.w, "open_document", json!({ "path": damaged })).unwrap_err();
    let reason = "(gamestate: unterminated block at byte 7)";
    let opened = app.entries("Open cut.sav, ");
    assert_eq!(opened.len(), 1);
    let said = format!("cut.sav is damaged or incomplete. {reason}");
    assert!(opened[0].ends_with(&said), "{opened:?}");

    let whole = app.home.join("whole.sav");
    std::fs::copy(SAMPLE, &whole).unwrap();
    let backup = app.home.join("whole.sav.bak-20260101-000000");
    let bytes = std::fs::read(SAMPLE).unwrap();
    std::fs::write(&backup, &bytes[..bytes.len() / 2]).unwrap();
    let args = json!({ "path": whole, "backup": backup, "discard": false });
    invoke::<Value>(&app.w, "restore_backup", args).unwrap_err();
    let restored = app.entries("Restore whole.sav from ");
    assert_eq!(restored.len(), 1);
    assert!(
        restored[0].contains("damaged or incomplete. (invalid Zip archive"),
        "{restored:?}"
    );

    let folder = app.home.join("gone");
    let args = json!({ "path": folder.join("copy.txt") });
    invoke::<SaveResult>(&app.w, "save_copy", args).unwrap_err();
    let copied = app.entries("Save a copy as copy.txt, ");
    assert_eq!(copied.len(), 1);
    assert!(copied[0].contains("its folder is missing"), "{copied:?}");
    assert_eq!(copied[0].matches("(os error ").count(), 1, "{copied:?}");

    let missing = app.home.join("missing.sav");
    invoke::<OpenResult>(&app.w, "open_document", json!({ "path": missing })).unwrap_err();
    let unopened = app.entries("Open missing.sav, ");
    let times = unopened[0].matches("(os error ").count();
    assert_eq!(
        times, 1,
        "a reason the message gives is not repeated: {unopened:?}"
    );

    assert!(path.exists());
    assert!(
        !app.log().to_lowercase().contains("ann lee"),
        "{}",
        app.log()
    );
}

#[test]
fn a_failure_and_an_app_error_are_one_entry_each() {
    let app = App::new();
    let error = SgfError::new(ErrorKind::Op, Message::new("errors.app.no_rolls"));
    let failure = json!({ "command": "add_random_system", "error": error });
    for _ in 0..3 {
        invoke::<()>(&app.w, "log_failure", failure.clone()).unwrap();
    }
    let entries = app.entries("add_random_system failed");
    assert_eq!(entries.len(), 1, "a repeat is dropped: {entries:?}");
    assert!(
        entries[0].ends_with("Op, errors.app.no_rolls: Systems can't be rolled for this document."),
        "{entries:?}"
    );

    let faked = format!(
        "boom\n2026-12-22 10:00:00Z Edit: made up{}",
        "x".repeat(50_000)
    );
    invoke::<()>(&app.w, "log_app_error", json!({ "text": faked })).unwrap();
    let log = app.log();
    assert!(
        log.contains("App error: boom\n    2026-12-22 10:00:00Z Edit"),
        "{log}"
    );
    assert!(log.len() < 6_000, "{} long", log.len());
}

#[test]
fn a_crash_in_an_edit_leaves_its_place_and_the_app_goes_on() {
    let (app, _) = App::with_open(SAMPLE, "a.sav");
    let turn = crashing(&app);
    let told = Arc::new(AtomicUsize::new(0));
    let heard = Arc::clone(&told);
    app.w.app_handle().listen_any(CRASHED_EVENT, move |_| {
        heard.fetch_add(1, Ordering::SeqCst);
    });
    assert!(!app.edit_crashed());

    let error = app.crash_an_edit();
    assert_eq!(error.message.key, "errors.app.crashed");
    let log = app.log();
    assert!(
        log.contains("Crash: the galaxy fell over\n    at "),
        "{log}"
    );
    assert!(log.contains("bug_report.rs:"), "{log}");
    assert!(
        log.contains("crash_an_edit"),
        "the trace names its frames: {log}"
    );
    assert!(app.edit_crashed());
    let deadline = Instant::now() + Duration::from_secs(10);
    while told.load(Ordering::SeqCst) == 0 {
        assert!(Instant::now() < deadline, "the app was not told");
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(turn);

    invoke::<EditResult>(&app.w, "apply_op", move_system(-150.0)).expect("the next edit");
    assert!(app.report().contains("unsaved edits, an edit crashed"));
    open(&app.w, SAMPLE);
    assert!(!app.edit_crashed(), "another document");
}

/// Crash whatever next reports that it is part of the way through a write.
fn crash_the_next_write(app: &App) {
    app.w.app_handle().listen_any(PROGRESS_EVENT, |event| {
        let progress: Value = serde_json::from_str(event.payload()).unwrap();
        assert!(progress["fraction"] == 0.0, "the write fell over");
    });
}

#[test]
fn a_crash_that_makes_no_edit_leaves_the_edits_whole() {
    let (app, _) = App::with_open(SCENARIO, "map.txt");
    let _turn = crashing(&app);
    let reads = with_open_mut::<_, ()>(app.w.app_handle().clone(), |session| {
        panic!("{} could not be rolled", session.title())
    });
    tauri::async_runtime::block_on(reads).expect_err("the roll crashed");
    assert!(!app.edit_crashed(), "nothing was applied yet");

    crash_the_next_write(&app);
    let moved = json!({ "op": { "type": "MoveSystem", "system": 2, "x": 12.5, "y": -60.25 } });
    invoke::<EditResult>(&app.w, "apply_op", moved).expect("move");
    let consent = json!({ "force": false, "acceptMismatches": true });
    let error = invoke::<SaveReply>(&app.w, "save", consent).unwrap_err();
    assert_eq!(error.message.key, "errors.app.crashed");
    assert!(!app.edit_crashed(), "a save changes no edit");
}

#[test]
fn a_crash_while_restoring_another_file_leaves_the_edits_whole() {
    let (app, _) = App::with_open(SCENARIO, "map.txt");
    let _turn = crashing(&app);
    let other = app.home.join("other.txt");
    let backup = app.home.join("other.txt.bak-20261208-204000");
    std::fs::copy(SCENARIO, &other).unwrap();
    std::fs::copy(SCENARIO, &backup).unwrap();
    crash_the_next_write(&app);
    let args = json!({ "path": other, "backup": backup, "discard": false });
    let error = invoke::<Value>(&app.w, "restore_backup", args).unwrap_err();
    assert_eq!(error.message.key, "errors.app.crashed");
    assert!(!app.edit_crashed());
}

#[test]
fn a_report_always_quotes_the_last_crash_before_the_newest_entries() {
    let app = App::new();
    let crash = |n: u32| {
        let trace = "  7: a_frame\n".repeat(500);
        note(app.w.app_handle(), &format!("Crash: number {n}\n{trace}"));
    };
    crash(1);
    crash(2);
    for i in 0..60 {
        let text = format!("Edit: Renamed {i} to Crash: {}", "é".repeat(900));
        note(app.w.app_handle(), &text);
    }
    let quotes_it = |report: &str| {
        let last = report.find("Crash: number 2").expect("the last crash");
        let newest = report.find("Renamed 59 to").expect("the newest entry");
        assert!(last < newest, "in the order they came");
        assert!(!report.contains("Renamed 10 to"));
        assert!(report.chars().count() <= 10_000);
    };
    quotes_it(&app.report());

    let left = as_left(&app);
    let log = log_files(&left).pop().expect("a log");
    std::fs::write(log.with_extension("crashed"), "").unwrap();
    let next = started(&left, &app.home);
    note(next.app_handle(), "Crash: of the new run");
    for i in 0..60 {
        note(next.app_handle(), &format!("since {i} {}", "x".repeat(900)));
    }
    let report = report(&next);
    quotes_it(&report);
    assert!(report.contains("Crash: of the new run") && report.contains("since 59 "));
}

#[test]
fn a_run_that_ended_in_a_crash_is_told_of_once_and_reported() {
    let (app, _) = App::with_open(SAMPLE, "a.sav");
    let left = as_left(&app);
    assert!(
        !crashed_last_time(&started(&left, &app.home)),
        "only killed"
    );

    // To the end, as another test's crash would mark this run again.
    let _turn = crashing(&app);
    app.crash_an_edit();
    let beside = started(&app.logs, &app.home);
    assert!(!crashed_last_time(&beside), "the run still lives");

    let left = as_left(&app);
    let next = started(&left, &app.home);
    assert!(crashed_last_time(&next));
    assert!(!crashed_last_time(&next), "asked once");
    let report = report(&next);
    assert!(report.contains("Crash: the galaxy fell over"), "{report}");
    assert!(report.chars().count() <= 10_000);
    assert!(!crashed_last_time(&started(&left, &app.home)), "told once");

    sgf_app_lib::closing(app.w.app_handle());
    let left = as_left(&app);
    assert!(
        !crashed_last_time(&started(&left, &app.home)),
        "closed as it should"
    );
}

#[test]
fn an_update_that_fails_to_install_leaves_the_run_as_it_was() {
    let (app, _) = App::with_open(SAMPLE, "a.sav");
    let fails = || {
        Err(SgfError::new(
            ErrorKind::Io,
            Message::new("errors.app.no_file"),
        ))
    };
    let last_line = || app.log().lines().last().unwrap().to_owned();
    let went_on = "Not closed: the update wasn't installed, so this run goes on";
    let crashed = || crashed_last_time(&started(&as_left(&app), &app.home));
    let _turn = crashing(&app);

    close_for(app.w.app_handle(), fails).expect_err("the installer didn't start");
    assert!(last_line().ends_with(went_on), "{}", last_line());
    assert!(!crashed(), "nothing crashed");

    app.crash_an_edit();
    close_for(app.w.app_handle(), fails).expect_err("the installer didn't start");
    assert!(last_line().ends_with(went_on), "{}", last_line());
    assert!(crashed(), "the crash before the install");

    sgf_app_lib::closing(app.w.app_handle());
    assert!(last_line().ends_with("Closed"), "{}", last_line());
    assert!(!crashed(), "closed as it should");
}

#[test]
fn a_report_says_what_is_open_and_stays_short() {
    let (app, _) = App::with_open(SCENARIO, "map.txt");
    let report = app.report();
    for part in [
        "- Galaxy Forge ",
        "Language: en",
        "- Document: scenario, map.txt, no unsaved",
    ] {
        assert!(report.contains(part), "{part} in {report}");
    }
    for i in 0..60 {
        note(
            app.w.app_handle(),
            &format!("entry {i} {}", "é".repeat(900)),
        );
    }
    let report = app.report();
    let length = report.chars().count();
    assert!((8_000..=10_000).contains(&length), "{length} long");
    assert!(report.contains("entry 59") && !report.contains("entry 10 "));
}

/// The whole text of a report, from a playset longer than a report names and a line longer than
/// it keeps.
#[test]
fn a_report_is_written_the_same_to_the_byte() {
    let (app, _) = App::with_open(SCENARIO, "map.txt");
    let install = hand_written(&app.home, &[("common/fx.txt", "")]);
    let user = app.home.join("Stellaris");
    std::fs::create_dir_all(user.join("mod/one")).unwrap();
    let mods: Vec<String> = (0..60).map(|i| format!("Mod {i:020}")).collect();
    for (i, name) in mods.iter().enumerate() {
        let descriptor = format!("name=\"{name}\"\npath=\"mod/one\"\n");
        std::fs::write(user.join(format!("mod/m{i}.mod")), descriptor).unwrap();
    }
    let enabled: Vec<String> = (0..60).map(|i| format!("mod/m{i}.mod")).collect();
    let playset = json!({ "disabled_dlcs": [], "enabled_mods": enabled });
    std::fs::write(user.join("dlc_load.json"), playset.to_string()).unwrap();
    let load = json!({ "installPath": install, "userDir": user, "mods": true });
    invoke::<Value>(&app.w, "load_game_data", load).expect("load game data");

    let language = "x".repeat(400);
    let report: String =
        invoke(&app.w, "bug_report", json!({ "language": language })).expect("a report");
    let log = app.log();
    let started = log.lines().next().expect("an entry");
    let (_, versions) = started.split_once("Started: ").expect("the first entry");
    let versions = versions.replacen("), ", ")\n- ", 1);
    let named: Vec<String> = mods[..50]
        .iter()
        .map(|name| format!("{name} (not from the Workshop)"))
        .collect();
    let entries: String = log
        .lines()
        .map(|line| {
            let line = format!("    {line}");
            match line.char_indices().nth(500) {
                Some((cut, _)) => format!("{}…\n", &line[..cut]),
                None => line + "\n",
            }
        })
        .collect();
    let expected = format!(
        "- {versions}\n\
         - Stellaris of an unknown version, install found\n\
         - Language: {}…\n\
         - Mods (60): {} and 10 more\n\
         - Document: scenario, map.txt, no unsaved edits\n\
         - Known problems: nothing off or warned\n\
         \nThe last log entries:\n\n{entries}",
        "x".repeat(340),
        named.join(", "),
    );
    assert_eq!(report, expected);
}

#[test]
fn a_save_in_an_unknown_shape_is_told_of_and_the_log_says_what() {
    let (app, path) = App::with_open(SAMPLE_45, "mine.sav");
    let unfamiliar = || invoke::<bool>(&app.w, "save_is_unfamiliar", json!({})).expect("asked");
    assert!(!unfamiliar());
    assert!(app.entries("Unfamiliar").is_empty());

    let save = archive::read_sav(&path).expect("read");
    let text = String::from_utf8(save.gamestate).expect("text");
    let renamed = text.replace("star_class=", "class=");
    archive::write_sav(&path, [renamed.as_bytes()].into_iter(), &save.meta).expect("write");
    open(&app.w, &path);
    assert!(unfamiliar());
    let entries = app.entries("Unfamiliar save: no galactic_object has star_class");
    assert_eq!(entries.len(), 1, "{}", app.log());
    let fact = "- Not recognised in it: no galactic_object has star_class\n";
    assert!(app.report().contains(fact), "{}", app.report());
}

#[test]
fn the_log_and_the_report_say_why_a_part_of_a_save_cant_be_read() {
    let (app, path) = App::with_open(SAMPLE_45, "mine.sav");
    let asked = || invoke::<bool>(&app.w, "save_is_unfamiliar", json!({})).expect("asked");
    asked();
    assert!(app.entries("Damaged").is_empty());

    let save = archive::read_sav(&path).expect("read");
    let text = String::from_utf8(save.gamestate).expect("text");
    let cut = text.replacen("\tradius=30\n", "\tradius=\n", 1);
    assert_ne!(cut, text);
    archive::write_sav(&path, [cut.as_bytes()].into_iter(), &save.meta).expect("write");
    open(&app.w, &path);
    asked();
    let entries = app.entries("Damaged save: nebula 0: '=' without a key at byte ");
    assert_eq!(entries.len(), 1, "{}", app.log());
    let fact = "- Damaged in it: nebula 0: '=' without a key at byte ";
    assert!(app.report().contains(fact), "{}", app.report());
}

#[test]
fn without_a_folder_nothing_is_logged() {
    let w = webview();
    open(&w, SCENARIO);
    assert!(w.state::<Log>().folder().is_none());
    assert!(w.state::<Log>().recent().is_empty());
    assert!(report(&w).contains("Document: scenario"));
    assert!(!crashed_last_time(&w));
}

#[test]
fn the_new_issue_holds_the_versions_and_nothing_of_the_players() {
    let (app, _) = App::with_open(SCENARIO, "map.txt");
    let url = new_issue_url(app.w.app_handle());
    let start = "https://github.com/IanHeinrich/stellaris-galaxy-forge/issues/new?title=&body=";
    assert!(url.starts_with(start), "{url}");
    let version = app.w.app_handle().package_info().version.to_string();
    assert!(url.contains(&version), "{url}");
    assert!(url.contains("attach+the+two+newest+log+files"), "{url}");
    let body = &url.to_lowercase()[start.len()..];
    for private in ["ann", "map.txt", "%5c", "users", "%3a%2f"] {
        assert!(!body.contains(private), "{private} in {url}");
    }
}
