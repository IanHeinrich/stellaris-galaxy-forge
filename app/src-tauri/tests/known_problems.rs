//! The list of edits known to be broken, from a stand-in for the download: when it is asked
//! for, what it turns off in the open document, and what is kept when a download fails.
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sgf_app_lib::commands::KNOWN_PROBLEMS_CHANGED_EVENT;
use sgf_app_lib::known_problems::{
    Body, Failed, KnownProblemsState, Origin, Pending, Reply, Source, look_again,
};
use sgf_app_lib::log::{Log, start_in};
use sgf_core::message::Message;
use sgf_core::views::{EditResult, ErrorKind, OpenResult};
use tauri::test::MockRuntime;
use tauri::{Listener, Manager, WebviewWindow};
use tokio::sync::oneshot;

use crate::common;
use common::{SCENARIO, hand_written, invoke, kind, open, webview};

const LIMIT: usize = 256 * 1024;

/// What the stand-in answers one request with.
enum Answer {
    Text(String),
    Status(u16),
    Offline,
    /// A body that never ends.
    Endless,
    /// The text sent through the channel, once it is.
    Later(oneshot::Receiver<String>),
}

struct Chunks {
    text: VecDeque<Vec<u8>>,
    endless: bool,
}

impl Body for Chunks {
    fn chunk(&mut self) -> Pending<'_, Result<Option<Vec<u8>>, Failed>> {
        let chunk = match self.endless {
            true => Some(vec![b' '; 4096]),
            false => self.text.pop_front(),
        };
        Box::pin(async { Ok(chunk) })
    }
}

/// Stands in for the download: answers in order, then as if offline.
#[derive(Default)]
struct Server {
    answers: Mutex<VecDeque<Answer>>,
    requests: AtomicUsize,
}

struct Download(Arc<Server>);

impl Source for Download {
    fn request(&self) -> Pending<'_, Result<Reply, Failed>> {
        let server = &self.0;
        server.requests.fetch_add(1, Ordering::SeqCst);
        let answer = server.answers.lock().unwrap().pop_front();
        Box::pin(async {
            let (status, text, endless) = match answer.unwrap_or(Answer::Offline) {
                Answer::Offline => return Err(Failed),
                Answer::Status(status) => (status, String::new(), false),
                Answer::Endless => (200, String::new(), true),
                Answer::Text(text) => (200, text, false),
                Answer::Later(text) => (200, text.await.map_err(|_| Failed)?, false),
            };
            let text = text.as_bytes().chunks(100).map(<[u8]>::to_vec).collect();
            Ok(Reply {
                status,
                body: Box::new(Chunks { text, endless }),
            })
        })
    }
}

/// An app whose download is `server`, with the events it has emitted counted.
struct App {
    w: WebviewWindow<MockRuntime>,
    server: Arc<Server>,
    copy: PathBuf,
    events: Arc<AtomicUsize>,
}

impl App {
    fn new(dir: &Path, answers: impl IntoIterator<Item = Answer>) -> Self {
        let w = webview();
        let server = Arc::new(Server::default());
        let copy = dir.join("data/known-problems.json");
        w.state::<KnownProblemsState>().read_from(Origin {
            source: Box::new(Download(Arc::clone(&server))),
            copy: Some(copy.clone()),
        });
        let events = Arc::new(AtomicUsize::new(0));
        let heard = Arc::clone(&events);
        w.app_handle()
            .listen_any(KNOWN_PROBLEMS_CHANGED_EVENT, move |_| {
                heard.fetch_add(1, Ordering::SeqCst);
            });
        let app = Self {
            w,
            server,
            copy,
            events,
        };
        app.answer(answers);
        app
    }

    fn answer(&self, answers: impl IntoIterator<Item = Answer>) {
        self.server.answers.lock().unwrap().extend(answers);
    }

    fn allow(&self, allowed: bool) {
        invoke::<()>(
            &self.w,
            "allow_known_problems",
            json!({ "allowed": allowed }),
        )
        .expect("pass the setting on");
    }

    fn requests(&self) -> usize {
        self.server.requests.load(Ordering::SeqCst)
    }

    fn events(&self) -> usize {
        self.events.load(Ordering::SeqCst)
    }

    fn is_off(&self) -> bool {
        match invoke::<Option<Message>>(&self.w, "check_op", json!({ "op": move_system() })) {
            Ok(None) => false,
            Ok(Some(refused)) if refused.key.starts_with("errors.op.turned_off.") => true,
            other => panic!("{other:?}"),
        }
    }

    /// Wait for the `n`th request. The one worker makes them all, so by then it has dealt
    /// with the answers to the earlier ones.
    fn asked(&self, n: usize) {
        wait(&format!("request {n}"), || self.requests() >= n);
        assert_eq!(self.requests(), n);
    }

    /// What an hour passing does, and the wait until its request, the `n`th, is made.
    fn an_hour_on(&self, n: usize) {
        look_again(self.w.app_handle());
        self.asked(n);
    }
}

fn wait(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < deadline, "no {what} in ten seconds");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Time for work that must not happen to happen, where there is nothing to wait for.
fn give_it_a_chance() {
    std::thread::sleep(Duration::from_millis(300));
}

fn move_system() -> Value {
    json!({ "type": "MoveSystem", "system": 2, "x": 12.5, "y": -60.25 })
}

fn list(problems: Value) -> String {
    json!({ "format": 1, "checked": "4.6.2", "problems": problems }).to_string()
}

/// A list that turns moving a system off, with `more` fields over the entry's own.
fn off(more: Value) -> String {
    let mut entry = json!({
        "ops": ["MoveSystem"],
        "level": "off",
        "harm": "crash",
        "title": "Moving a system",
        "issue": 317,
    });
    let fields = entry.as_object_mut().expect("an entry");
    fields.extend(more.as_object().expect("fields").clone());
    list(json!([entry]))
}

fn off_everywhere() -> String {
    off(json!({}))
}

fn keep(copy: &Path, text: &str) {
    std::fs::create_dir_all(copy.parent().expect("a folder")).expect("the data folder");
    std::fs::write(copy, text).expect("a copy on disk");
}

#[test]
fn an_allowed_list_turns_an_edit_off_in_the_open_document_and_the_next() {
    let dir = tempfile::tempdir().unwrap();
    let app = App::new(dir.path(), [Answer::Text(off_everywhere())]);
    open(&app.w, SCENARIO);
    assert!(!app.is_off());

    app.allow(true);
    wait("change", || app.events() == 1);
    assert!(
        app.is_off(),
        "the event comes once the session has the list"
    );
    assert_eq!(
        kind(invoke::<EditResult>(
            &app.w,
            "apply_op",
            json!({ "op": move_system() })
        )),
        ErrorKind::Op
    );

    open(&app.w, SCENARIO);
    assert!(app.is_off(), "another document");
    invoke::<OpenResult>(&app.w, "reload_document", json!({ "discard": true })).expect("reload");
    assert!(app.is_off(), "the file read again");
    invoke::<()>(&app.w, "unload_game_data", json!({})).expect("unload");
    assert!(app.is_off(), "game data gone");
    assert_eq!(app.requests(), 1);
    assert_eq!(
        std::fs::read_to_string(&app.copy).expect("the copy on disk"),
        off_everywhere()
    );
}

#[test]
fn an_edit_turned_off_stays_off_in_a_copy_of_a_backup() {
    let dir = tempfile::tempdir().unwrap();
    let app = App::new(dir.path(), [Answer::Text(off_everywhere())]);
    let path = dir.path().join("map.txt");
    let backup = dir.path().join("map.txt.bak-20261208-204000");
    std::fs::copy(SCENARIO, &path).unwrap();
    std::fs::copy(SCENARIO, &backup).unwrap();
    open(&app.w, &path);
    app.allow(true);
    wait("change", || app.events() == 1);
    assert!(app.is_off());

    let args = json!({ "path": path, "backup": backup });
    invoke::<OpenResult>(&app.w, "open_backup_copy", args).expect("open a copy");
    assert!(app.is_off());
}

#[test]
fn a_list_in_force_is_logged_with_what_it_turns_off_and_what_was_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let text = off(json!({ "ops": ["MoveSystem", "MoveGalaxy"] }));
    let app = App::new(dir.path(), [Answer::Text(text)]);
    start_in(app.w.app_handle(), dir.path().join("logs"), None);
    app.allow(true);
    wait("change", || app.events() == 1);

    let log = app.w.state::<Log>().recent();
    let entry = log.last().expect("an entry");
    assert!(
        entry.ends_with(
            "Known problems: 1 in the list, skipped MoveGalaxy of entry 0; off: Moving a system"
        ),
        "{log:?}"
    );
    let report: String =
        invoke(&app.w, "problem_report", json!({ "language": "en" })).expect("a report");
    assert!(
        report.contains("- Known problems: off: Moving a system\n"),
        "{report}"
    );
}

#[test]
fn nothing_is_asked_for_or_turned_off_until_the_player_allows_it() {
    let dir = tempfile::tempdir().unwrap();
    let app = App::new(dir.path(), []);
    keep(&app.copy, &off_everywhere());
    open(&app.w, SCENARIO);
    assert!(!app.is_off());

    app.allow(false);
    look_again(app.w.app_handle());
    give_it_a_chance();
    assert!(!app.is_off());
    assert_eq!((app.requests(), app.events()), (0, 0));
}

#[test]
fn turning_the_setting_off_frees_the_edit_and_on_again_uses_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let app = App::new(dir.path(), [Answer::Text(off_everywhere())]);
    open(&app.w, SCENARIO);
    app.allow(true);
    wait("change", || app.events() == 1);

    app.allow(false);
    wait("change", || app.events() == 2);
    look_again(app.w.app_handle());
    give_it_a_chance();
    assert!(!app.is_off());
    assert_eq!((app.requests(), app.events()), (1, 2), "an hour on");

    app.allow(true);
    wait("change", || app.events() == 3);
    assert!(app.is_off(), "from the copy, as the download now fails");
    app.asked(2);
}

#[test]
fn a_list_that_arrives_after_the_setting_was_turned_off_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let (send, later) = oneshot::channel();
    let (_held, never) = oneshot::channel();
    let app = App::new(dir.path(), [Answer::Later(later), Answer::Later(never)]);
    open(&app.w, SCENARIO);
    app.allow(true);
    app.asked(1);

    app.allow(false);
    app.allow(true);
    send.send(off_everywhere()).expect("the request is waiting");
    app.asked(2);

    assert!(!app.is_off());
    assert!(!app.copy.exists());
    assert_eq!(app.events(), 0);
}

#[test]
fn a_download_that_fails_keeps_the_last_good_copy() {
    let dir = tempfile::tempdir().unwrap();
    let huge = off_everywhere() + &" ".repeat(LIMIT);
    let app = App::new(
        dir.path(),
        [
            Answer::Text(off_everywhere()),
            Answer::Offline,
            Answer::Status(404),
            Answer::Endless,
            Answer::Text(huge),
            Answer::Text("{ \"format\": 1, \"probl".to_owned()),
            Answer::Text(json!({ "format": 2, "problems": [] }).to_string()),
        ],
    );
    open(&app.w, SCENARIO);
    app.allow(true);
    app.asked(1);
    for request in 2..=8 {
        app.an_hour_on(request);
        assert!(app.is_off(), "after request {}", request - 1);
        assert_eq!(
            std::fs::read_to_string(&app.copy).expect("the copy on disk"),
            off_everywhere(),
            "after request {}",
            request - 1
        );
    }
    assert_eq!(app.events(), 1);
}

#[test]
fn the_copy_on_disk_applies_at_the_next_start_before_the_download_answers() {
    let dir = tempfile::tempdir().unwrap();
    let (send, later) = oneshot::channel();
    let app = App::new(dir.path(), [Answer::Later(later)]);
    keep(&app.copy, &off_everywhere());
    open(&app.w, SCENARIO);

    app.allow(true);
    app.asked(1);
    assert!(app.is_off());
    assert_eq!(app.events(), 1);

    send.send(list(json!([]))).expect("the request is waiting");
    wait("change", || app.events() == 2);
    assert!(!app.is_off(), "the new list has it on");
}

#[test]
fn a_copy_on_disk_that_cannot_be_read_turns_nothing_off() {
    let dir = tempfile::tempdir().unwrap();
    let app = App::new(dir.path(), []);
    keep(&app.copy, "{ half");
    open(&app.w, SCENARIO);
    app.allow(true);
    app.asked(1);
    assert!(!app.is_off());
    assert_eq!(app.events(), 0);
}

#[test]
fn the_same_list_again_is_no_change_and_allowing_twice_asks_once() {
    let dir = tempfile::tempdir().unwrap();
    let same = || Answer::Text(off_everywhere());
    let app = App::new(dir.path(), [same(), same(), same()]);
    open(&app.w, SCENARIO);
    app.allow(true);
    app.allow(true);
    wait("change", || app.events() == 1);
    assert_eq!(app.requests(), 1);

    for request in 2..=4 {
        app.an_hour_on(request);
    }
    assert_eq!(app.events(), 1);
}

fn write_version(install: &Path, version: &str) {
    let settings = json!({ "rawVersion": version }).to_string();
    std::fs::write(install.join("launcher-settings.json"), settings).expect("launcher settings");
}

fn load(w: &WebviewWindow<MockRuntime>, install: &Path) {
    invoke::<Value>(
        w,
        "load_game_data",
        json!({ "installPath": install, "mods": false }),
    )
    .unwrap_or_else(|e| panic!("load game data: {}", e.message));
}

#[test]
fn a_game_update_matches_the_list_again_and_asks_for_a_new_one() {
    let dir = tempfile::tempdir().unwrap();
    let install = hand_written(dir.path(), &[("common/defines/00_defines.txt", "")]);
    write_version(&install, "v4.6.2");
    let (_held, never) = oneshot::channel();
    let app = App::new(
        dir.path(),
        [
            Answer::Text(off(json!({ "game": [">=4.7"] }))),
            Answer::Later(never),
        ],
    );
    open(&app.w, SCENARIO);
    load(&app.w, &install);
    app.allow(true);
    wait("change", || app.events() == 1);
    assert!(!app.is_off(), "4.6.2 is not in the range");

    write_version(&install, "v4.7.0");
    wait("change", || app.events() == 2);
    assert!(app.is_off(), "before the download answers");
    app.asked(2);
}

#[test]
fn a_version_that_cannot_be_read_leaves_the_last_one_known() {
    let dir = tempfile::tempdir().unwrap();
    let install = hand_written(dir.path(), &[("common/defines/00_defines.txt", "")]);
    write_version(&install, "v4.7.0");
    let app = App::new(
        dir.path(),
        [Answer::Text(off(json!({ "game": [">=4.7"] })))],
    );
    open(&app.w, SCENARIO);
    load(&app.w, &install);
    app.allow(true);
    wait("change", || app.events() == 1);
    assert!(app.is_off());

    let settings = install.join("launcher-settings.json");
    std::fs::write(&settings, "{ \"rawVers").expect("half a file");
    app.an_hour_on(2);
    assert!(app.is_off(), "half written");
    std::fs::remove_file(&settings).expect("remove the file");
    app.an_hour_on(3);
    assert!(app.is_off(), "missing");
    load(&app.w, &install);
    assert!(app.is_off(), "missing as the same install loads again");
    assert_eq!(app.events(), 1);

    invoke::<()>(&app.w, "unload_game_data", json!({})).expect("unload");
    assert!(!app.is_off(), "no install, no version");
}

#[test]
fn the_app_reads_what_is_known_about_the_open_document() {
    let dir = tempfile::tempdir().unwrap();
    let install = hand_written(dir.path(), &[("common/defines/00_defines.txt", "")]);
    write_version(&install, "v4.7.1");
    let entry = |ops: Value, more: Value| {
        let mut entry = json!({
            "ops": ops,
            "game": [">=4.7"],
            "level": "off",
            "harm": "crash",
            "title": "Moving a system",
        });
        let fields = entry.as_object_mut().expect("an entry");
        fields.extend(more.as_object().expect("fields").clone());
        entry
    };
    let problems = json!([
        entry(json!(["MoveBody"]), json!({})),
        entry(
            json!(["DeleteSystem", "MoveSystem"]),
            json!({ "issue": 317 })
        ),
        entry(
            json!(["AddMegastructure"]),
            json!({ "level": "warn", "content": "ring_*" })
        ),
    ]);
    let app = App::new(dir.path(), [Answer::Text(list(problems))]);
    let read = || invoke::<Value>(&app.w, "known_problems", json!({}));
    assert_eq!(read().expect_err("no document").kind, ErrorKind::NoSession);

    open(&app.w, SCENARIO);
    load(&app.w, &install);
    assert_eq!(
        read().expect("read"),
        json!({ "problems": [], "unchecked_game": null })
    );
    invoke::<EditResult>(&app.w, "apply_op", json!({ "op": move_system() })).expect("move");
    let edits = || invoke::<Value>(&app.w, "turned_off_edits", json!({})).expect("read");
    assert_eq!(edits(), json!([]));

    app.allow(true);
    wait("change", || app.events() == 1);
    let moving = json!({
        "ops": ["MoveSystem"],
        "content": null,
        "level": "off",
        "harm": "crash",
        "title": "Moving a system",
        "issue": 317,
        "version": "4.7.1",
        "fixed_by_update": false,
        "message": {
            "key": "errors.op.turned_off.crash.game",
            "args": { "version": "4.7.1" },
        },
    });
    let known = read().expect("read");
    assert_eq!(known["unchecked_game"], "4.7");
    assert_eq!(known["problems"][0], moving);
    assert_eq!(known["problems"][1]["ops"], json!(["AddMegastructure"]));
    assert_eq!(known["problems"][1]["content"], "ring_*");
    assert_eq!(known["problems"].as_array().expect("a list").len(), 2);

    let batch = json!({
        "type": "Batch",
        "description": { "key": "ops.moved" },
        "ops": [move_system()],
    });
    for op in [move_system(), batch] {
        let refused = invoke::<Value>(&app.w, "apply_op", json!({ "op": op })).expect_err("off");
        assert_eq!(json!(refused.problem), moving);
    }

    assert_eq!(edits()[0]["entry"]["seq"], 1);
    assert_eq!(edits()[0]["problem"], moving);
    invoke::<Value>(&app.w, "undo", json!({})).expect("undo");
    assert_eq!(edits(), json!([]));
}
