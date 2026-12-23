//! Sending a bug report to a stand-in for the report server: what goes, in which order, and
//! what the player is told when it doesn't.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sgf_app_lib::bug_report::{BugReportState, Origin};
use sgf_app_lib::commands::BUG_REPORT_EVENT;
use sgf_app_lib::log::start_in;
use sgf_core::views::{EditResult, SaveReply};
use tauri::test::MockRuntime;
use tauri::{Listener, Manager, Url, WebviewWindow};
use tempfile::TempDir;

use crate::common::{SAMPLE, invoke, open, webview};

const TICKET: &str = "ticket-5e5e";
const CONTACT: &str = "ann@example.com";
const WHAT: &str = "The map went blank";
const NUMBER: &str = "GF-ACDEFG";
const TICKETS: &str = "POST /v1/tickets";
const READY: &str = "GET /v1/tickets/current";
const REPORT: &str = "POST /v1/report";
const DONE: &str = "POST /v1/report/done";
const LOG: &str = "PUT /v1/report/files/log";
const PREVIOUS_LOG: &str = "PUT /v1/report/files/previous-log";
const GAME_LOG: &str = "PUT /v1/report/files/game-log";
const DOCUMENT: &str = "PUT /v1/report/files/document";
const BACKUP: &str = "PUT /v1/report/files/backup";
const EVERY_FILE: [&str; 5] = ["log", "previous-log", "game-log", "document", "backup"];

enum Answer {
    /// `{base}` in it stands for the server's own address.
    Json(u16, Value),
    /// What the proxy in front of the server says.
    Empty(u16),
    Redirect(String),
    /// The connection ends once the request is read.
    HangUp,
    /// The request's body is never read.
    Stall,
    /// What it holds, a second later.
    Slow(Box<Self>),
}

struct Request {
    /// The method and the path.
    route: String,
    head: String,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.head.lines().find_map(|line| {
            let (key, value) = line.split_once(": ")?;
            key.eq_ignore_ascii_case(name).then_some(value.trim_end())
        })
    }
}

/// How the stand-in answers the nth request for a route, counted from 1; `None` answers as the
/// server does when all is well.
type Script = dyn Fn(&str, usize) -> Option<Answer> + Send + Sync;

/// Stands in for the report server.
struct Server {
    base: Url,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl Server {
    fn start(script: Arc<Script>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let base = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (script, seen) = (Arc::clone(&script), Arc::clone(&seen));
                std::thread::spawn(move || serve(stream, &*script, &seen));
            }
        });
        Self {
            base: Url::parse(&base).unwrap(),
            requests,
        }
    }

    fn routes(&self) -> Vec<String> {
        let requests = self.requests.lock().unwrap();
        requests.iter().map(|r| r.route.clone()).collect()
    }

    fn count(&self, route: &str) -> usize {
        self.routes().iter().filter(|r| *r == route).count()
    }

    fn body(&self, route: &str) -> Vec<u8> {
        let requests = self.requests.lock().unwrap();
        let request = requests.iter().rfind(|r| r.route == route);
        request.expect("such a request").body.clone()
    }

    fn json(&self, route: &str) -> Value {
        serde_json::from_slice(&self.body(route)).expect("JSON")
    }
}

/// Take one request and answer it. The connection isn't used again.
fn serve(stream: TcpStream, script: &Script, seen: &Mutex<Vec<Request>>) {
    let mut reader = BufReader::new(&stream);
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") {
        if reader.read_line(&mut head).unwrap_or(0) == 0 {
            return;
        }
    }
    let route = head.split(" HTTP/").next().unwrap().to_owned();
    let request = Request {
        route: route.clone(),
        head,
        body: Vec::new(),
    };
    let length = request.header("content-length").map(|n| n.parse().unwrap());
    let host = request.header("host").unwrap_or_default().to_owned();
    let (at, nth) = {
        let mut seen = seen.lock().unwrap();
        seen.push(request);
        let nth = seen.iter().filter(|r| r.route == route).count();
        (seen.len() - 1, nth)
    };
    let answer = script(&route, nth).unwrap_or_else(|| all_well(&route));
    if let Answer::Stall = answer {
        std::thread::sleep(Duration::from_secs(20));
        return;
    }
    let mut body = vec![0; length.unwrap_or(0)];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    seen.lock().unwrap()[at].body = body;
    let base = format!("http://{host}");
    let answer = match answer {
        Answer::Slow(answer) => {
            std::thread::sleep(Duration::from_secs(1));
            *answer
        }
        answer => answer,
    };
    let (status, more, body) = match answer {
        Answer::Json(status, body) => {
            let body = body.to_string().replace("{base}", &base);
            (status, String::new(), body)
        }
        Answer::Empty(status) => (status, String::new(), String::new()),
        Answer::Redirect(to) => (302, format!("Location: {to}\r\n"), String::new()),
        Answer::HangUp | Answer::Stall | Answer::Slow(_) => return,
    };
    let _ = write!(
        &stream,
        "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n{more}Connection: close\r\n\r\n{body}",
        body.len()
    );
}

/// The server's own answers, with a field no version of the app knows.
fn all_well(route: &str) -> Answer {
    match route {
        TICKETS => ticket(json!({})),
        READY => Answer::Json(200, json!({ "ready": true, "news": 1 })),
        REPORT => Answer::Json(201, json!({ "number": NUMBER, "news": 1 })),
        DONE => Answer::Json(200, json!({})),
        _ => Answer::Json(201, json!({})),
    }
}

/// A ticket, with the fields of `other` in place of the usual ones.
fn ticket(other: Value) -> Answer {
    let mut ticket = json!({
        "ticket": TICKET, "max_total_bytes": 60_000_000, "files": true, "check_url": null,
        "news": { "a": 1 },
    });
    let fields = ticket.as_object_mut().unwrap();
    fields.extend(other.as_object().unwrap().clone());
    Answer::Json(200, ticket)
}

fn refusal(status: u16, code: &str) -> Option<Answer> {
    Some(Answer::Json(status, json!({ "error": code })))
}

/// The app of a player with a save open, edited and saved over, and logs to send.
struct App {
    w: WebviewWindow<MockRuntime>,
    server: Server,
    /// The pages opened in the browser.
    browsed: Arc<Mutex<Vec<String>>>,
    phases: Arc<Mutex<Vec<Value>>>,
    logs: PathBuf,
    save: PathBuf,
    user: PathBuf,
    dir: TempDir,
}

impl App {
    fn new(script: impl Fn(&str, usize) -> Option<Answer> + Send + Sync + 'static) -> Self {
        let server = Server::start(Arc::new(script));
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("Ann Lee");
        let (logs, user) = (home.join("app logs"), home.join("Stellaris"));
        std::fs::create_dir_all(user.join("logs")).unwrap();
        let line = format!("[09:00:00] Bad file: {}/mod/a.txt\n", home.display());
        std::fs::write(user.join("logs/error.log"), line).unwrap();
        start_in(webview().app_handle(), logs.clone(), Some(&home));
        let w = webview();
        start_in(w.app_handle(), logs.clone(), Some(&home));

        let browsed = Arc::new(Mutex::new(Vec::new()));
        let pages = Arc::clone(&browsed);
        let origin = Origin {
            base: server.base.clone(),
            browse: Box::new(move |page| {
                pages.lock().unwrap().push(page.to_owned());
                true
            }),
        };
        let state = w.app_handle().state::<BugReportState>();
        state.send_to(origin);
        state.copy_to(dir.path().join("copies"));
        let phases = Arc::new(Mutex::new(Vec::new()));
        let told = Arc::clone(&phases);
        w.app_handle().listen(BUG_REPORT_EVENT, move |event| {
            let phase = serde_json::from_str(event.payload()).unwrap();
            told.lock().unwrap().push(phase);
        });

        let save = home.join("2210.01.01.sav");
        std::fs::copy(SAMPLE, &save).unwrap();
        open(&w, &save);
        let app = Self {
            w,
            server,
            browsed,
            phases,
            logs,
            save,
            user,
            dir,
        };
        app.edit_and_save(-150.0);
        app
    }

    fn edit_and_save(&self, x: f64) {
        self.edit(x);
        self.save("save", json!({ "force": false, "acceptMismatches": true }));
    }

    fn edit(&self, x: f64) {
        let op = json!({ "op": { "type": "MoveSystem", "system": 0, "x": x, "y": 60.0 } });
        invoke::<EditResult>(&self.w, "apply_op", op).expect("move");
    }

    fn save(&self, command: &str, args: Value) {
        let saved: SaveReply = invoke(&self.w, command, args).expect("save");
        assert!(matches!(saved, SaveReply::Saved(_)));
    }

    fn files(&self) -> Vec<Value> {
        let folders = json!({ "userDir": self.user });
        invoke(&self.w, "bug_report_files", folders).expect("the files")
    }

    /// The path of the file offered as `kind`, which is in the folder of the save or of the logs.
    fn offered(&self, kind: &str) -> Option<PathBuf> {
        let files = self.files();
        let file = files.iter().find(|file| file["kind"] == kind)?;
        let name = file["name"].as_str().unwrap();
        let folders = [self.save.parent().unwrap(), &self.logs];
        let path = folders.map(|folder| folder.join(name));
        let path = path.into_iter().find(|path| path.exists());
        Some(path.expect("the file is there"))
    }

    fn send(&self, files: &[&str]) -> Value {
        send(&self.w, &self.user, WHAT, files)
    }

    fn log(&self) -> String {
        let logs = std::fs::read_dir(&self.logs).unwrap();
        let logs = logs.map(|file| std::fs::read_to_string(file.unwrap().path()));
        logs.map(Result::unwrap_or_default).collect()
    }

    fn phases(&self, phase: &str) -> Vec<Value> {
        let told = self.phases.lock().unwrap();
        let such = told.iter().filter(|told| told["phase"] == phase);
        such.cloned().collect()
    }

    fn wait_for(&self, what: &str, there: impl Fn(&Self) -> bool) {
        let started = Instant::now();
        while !there(self) {
            assert!(started.elapsed() < Duration::from_secs(10), "no {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Cancel once `there`; how the report sending `files` ended, which it does soon.
    fn cancel_when(&self, files: &[&str], what: &str, there: impl Fn(&Self) -> bool) -> Value {
        let (w, user) = (self.w.clone(), self.user.clone());
        let files: Vec<String> = files.iter().map(|&file| file.to_owned()).collect();
        let sending = std::thread::spawn(move || {
            let files: Vec<&str> = files.iter().map(String::as_str).collect();
            send(&w, &user, WHAT, &files)
        });
        self.wait_for(what, there);
        let cancelled = Instant::now();
        invoke::<()>(&self.w, "cancel_bug_report", json!({})).expect("cancel");
        let outcome = sending.join().unwrap();
        assert!(cancelled.elapsed() < Duration::from_secs(5));
        outcome
    }
}

fn send(w: &WebviewWindow<MockRuntime>, user: &Path, what: &str, files: &[&str]) -> Value {
    let form = json!({
        "what": what, "before": " ", "place": "game", "contact": CONTACT,
        "report": "- Galaxy Forge 1.0\n", "language": "en", "files": files,
    });
    let args = json!({ "form": form, "userDir": user });
    invoke(w, "send_bug_report", args).expect("an outcome")
}

fn sent(missing: &[(&str, &str)]) -> Value {
    let missing = missing
        .iter()
        .map(|(kind, reason)| json!({ "kind": kind, "reason": reason }));
    json!({ "outcome": "sent", "number": NUMBER, "missing": missing.collect::<Vec<_>>() })
}

fn not_sent(failure: Value) -> Value {
    json!({ "outcome": "not_sent", "failure": failure })
}

#[test]
fn a_report_arrives_with_the_text_first_and_every_file_as_it_is() {
    let app = App::new(|_, _| None);
    let app_version = app.w.app_handle().package_info().version.to_string();
    let outcome = app.send(&EVERY_FILE);

    assert_eq!(outcome, sent(&[]));
    assert_eq!(
        app.server.routes(),
        [
            TICKETS,
            REPORT,
            LOG,
            PREVIOUS_LOG,
            GAME_LOG,
            DOCUMENT,
            BACKUP,
            DONE
        ]
    );
    assert_eq!(
        app.server.json(TICKETS),
        json!({ "app_version": app_version })
    );
    assert_eq!(
        app.server.json(REPORT),
        json!({
            "what": WHAT, "before": null, "place": "game", "contact": CONTACT,
            "report": "- Galaxy Forge 1.0\n", "language": "en", "app_version": app_version,
        })
    );
    assert_eq!(
        app.server.body(DOCUMENT),
        std::fs::read(&app.save).unwrap(),
        "the save as it is on disk"
    );
    assert_eq!(app.server.body(BACKUP), std::fs::read(SAMPLE).unwrap());
    let game_log = String::from_utf8(app.server.body(GAME_LOG)).unwrap();
    assert!(!game_log.contains("Ann Lee"), "{game_log}");
    assert!(game_log.contains("Bad file: ~"), "{game_log}");
    assert!(
        String::from_utf8(app.server.body(LOG))
            .unwrap()
            .contains("Galaxy Forge")
    );

    for request in app.server.requests.lock().unwrap().iter() {
        let route = &request.route;
        let ticket = request.header("authorization");
        assert_eq!(ticket.is_some(), route != TICKETS, "{route}");
        assert_eq!(request.header("transfer-encoding"), None, "{route}");
        for name in ["Ann", "2210", ".sav", "error.log"] {
            assert!(!request.head.contains(name), "{}", request.head);
        }
    }
    let copies = std::fs::read_dir(app.dir.path().join("copies")).unwrap();
    let copies: Vec<_> = copies.map(|copy| copy.unwrap().file_name()).collect();
    assert_eq!(copies, ["lock"]);
    let sending = app.phases("sending");
    let (first, last) = (&sending[0], sending.last().unwrap());
    assert_eq!(first["sent"], 0);
    assert_eq!(last["sent"], last["total"]);
    let bytes: usize = [REPORT, LOG, PREVIOUS_LOG, GAME_LOG, DOCUMENT, BACKUP]
        .map(|route| app.server.body(route).len())
        .iter()
        .sum();
    assert_eq!(last["total"], bytes);

    let log = app.log();
    assert!(log.contains(&format!("Bug report {NUMBER} sent")), "{log}");
    for secret in [CONTACT, TICKET, WHAT] {
        assert!(!log.contains(secret), "{log}");
    }
}

#[test]
fn a_file_is_offered_only_when_it_is_there_and_goes_only_when_it_is_ticked() {
    let app = App::new(|_, _| None);
    let kinds: Vec<Value> = app
        .files()
        .iter()
        .map(|file| file["kind"].clone())
        .collect();
    assert_eq!(kinds, EVERY_FILE);
    let document = &app.files()[3];
    assert_eq!(document["name"], "2210.01.01.sav");
    assert_eq!(
        document["size"],
        std::fs::metadata(&app.save).unwrap().len()
    );

    app.edit_and_save(-140.0);
    let backup = app.offered("backup").unwrap();
    let before = std::fs::read(SAMPLE).unwrap();
    assert_eq!(std::fs::read(&backup).unwrap(), before, "not the newest");
    let keep = json!({ "backup": backup, "keep": true });
    invoke::<Value>(&app.w, "keep_backup", keep).expect("keep it");
    let backup = app.offered("backup").expect("under its new name");
    assert_eq!(std::fs::read(&backup).unwrap(), before);

    std::fs::remove_file(app.user.join("logs/error.log")).unwrap();
    open(&app.w, &app.save);
    let kinds: Vec<Value> = app
        .files()
        .iter()
        .map(|file| file["kind"].clone())
        .collect();
    assert_eq!(kinds, ["log", "previous-log", "document"], "opened anew");

    assert_eq!(app.send(&["log", "backup"]), sent(&[("backup", "failed")]));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, LOG, DONE]);
}

#[test]
fn a_file_that_fails_is_tried_again_once_and_keeps_nothing_else_back() {
    let app = App::new(|route, nth| match (route, nth) {
        (LOG, 1) => refusal(500, "server_error"),
        (PREVIOUS_LOG, 1) => Some(Answer::HangUp),
        // The first try had arrived after all.
        (PREVIOUS_LOG, 2) => refusal(409, "already_sent"),
        (GAME_LOG, _) => Some(Answer::Empty(502)),
        (DOCUMENT, _) => Some(Answer::Empty(413)),
        _ => None,
    });
    let missing = [("game-log", "failed"), ("document", "too_large")];
    assert_eq!(app.send(&EVERY_FILE), sent(&missing));
    let tries = [LOG, PREVIOUS_LOG, GAME_LOG, DOCUMENT, BACKUP, DONE];
    assert_eq!(
        tries.map(|route| app.server.count(route)),
        [2, 2, 2, 1, 1, 1]
    );
    let log = app.log();
    let said = "game-log not sent: refused with 502, document not sent: refused with 413";
    assert!(log.contains(said), "{log}");
}

#[test]
fn a_ticket_lost_before_the_report_is_replaced_once() {
    let app = App::new(|route, nth| match (route, nth) {
        (REPORT, 1) => refusal(401, "ticket"),
        _ => None,
    });
    assert_eq!(app.send(&["log"]), sent(&[]));
    let routes = [TICKETS, REPORT, TICKETS, REPORT, LOG, DONE];
    assert_eq!(app.server.routes(), routes);

    let app = App::new(|route, _| match route {
        REPORT => refusal(401, "ticket"),
        _ => None,
    });
    let outcome = app.send(&["log"]);
    assert_eq!(outcome, not_sent(json!({ "reason": "server_error" })));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, TICKETS, REPORT]);
}

#[test]
fn a_ticket_lost_after_the_report_loses_the_files_and_sends_no_second_report() {
    let app = App::new(|route, _| match route {
        PREVIOUS_LOG => refusal(401, "ticket"),
        _ => None,
    });
    let missing = [("previous-log", "failed"), ("document", "failed")];
    let outcome = app.send(&["log", "previous-log", "document"]);
    assert_eq!(outcome, sent(&missing));
    let routes = [TICKETS, REPORT, LOG, PREVIOUS_LOG, DONE];
    assert_eq!(app.server.routes(), routes);
}

#[test]
fn a_lost_answer_or_a_busy_server_is_asked_again() {
    let busy = || {
        let busy = json!({ "error": "busy", "retry_after": 1 });
        Some(Answer::Json(503, busy))
    };
    let app = App::new(move |route, nth| match (route, nth) {
        (REPORT, 1) => Some(Answer::HangUp),
        (TICKETS | LOG, 1 | 2) => busy(),
        (PREVIOUS_LOG, _) => busy(),
        _ => None,
    });
    let outcome = app.send(&["log", "previous-log", "document"]);
    assert_eq!(outcome, sent(&[("previous-log", "failed")]));
    let tries = [TICKETS, REPORT, LOG, PREVIOUS_LOG, DOCUMENT, DONE];
    assert_eq!(
        tries.map(|route| app.server.count(route)),
        [3, 2, 3, 3, 1, 1]
    );
}

#[test]
fn a_refused_report_says_why() {
    let said = |code: &str, seconds: u32| json!({ "error": code, "retry_after": seconds });
    let later =
        |reason: &str, seconds: Option<u32>| json!({ "reason": reason, "retry_after": seconds });
    let error = json!({ "reason": "server_error" });
    for (status, answer, failure) in [
        (
            429,
            said("too_many_requests", 1800),
            later("too_many_reports", Some(1800)),
        ),
        (
            429,
            said("too_many_this_hour", 900),
            later("unavailable", Some(900)),
        ),
        (
            429,
            said("too_many_today", 7200),
            later("unavailable", Some(7200)),
        ),
        (
            429,
            json!({ "error": "tea_time" }),
            later("unavailable", None),
        ),
        (
            503,
            said("tea_time", 3600),
            later("unavailable", Some(3600)),
        ),
        (
            503,
            json!({ "error": "closed" }),
            json!({ "reason": "closed" }),
        ),
        (400, json!({ "error": "invalid" }), error.clone()),
        (200, json!({}), error),
    ] {
        let said = answer.clone();
        let app = App::new(move |_, _| Some(Answer::Json(status, answer.clone())));
        assert_eq!(app.send(&["log"]), not_sent(failure), "{said}");
        assert_eq!(app.server.routes(), [TICKETS], "{said}");
        assert!(app.log().contains("Bug report not sent"));
    }

    // From the proxy in front of a server that is down.
    let app = App::new(|_, _| Some(Answer::Empty(502)));
    assert_eq!(app.send(&[]), not_sent(later("unavailable", None)));
}

#[test]
fn a_redirect_is_not_followed() {
    let other = Server::start(Arc::new(|_, _| None));
    let to = other.base.join("v1/tickets").unwrap().to_string();
    let app = App::new(move |_, _| Some(Answer::Redirect(to.clone())));
    let failure = json!({ "reason": "server_error" });
    assert_eq!(app.send(&["log"]), not_sent(failure));
    assert!(other.routes().is_empty());
}

#[test]
fn a_server_out_of_reach_is_no_connection() {
    let app = App::new(|_, _| Some(Answer::HangUp));
    let failure = not_sent(json!({ "reason": "no_connection" }));
    assert_eq!(app.send(&["log"]), failure);

    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    let w = webview();
    w.app_handle().state::<BugReportState>().send_to(Origin {
        base: Url::parse(&base).unwrap(),
        browse: Box::new(|_| false),
    });
    assert_eq!(send(&w, &app.user, WHAT, &[]), failure);
}

#[test]
fn a_report_cancelled_during_a_file_counts_without_the_rest() {
    let app = App::new(|route, _| match route {
        DOCUMENT => Some(Answer::Stall),
        _ => None,
    });
    let files = ["log", "document", "backup"];
    let outcome = app.cancel_when(&files, "upload", |app| app.server.count(DOCUMENT) > 0);
    let missing = [("document", "cancelled"), ("backup", "cancelled")];
    assert_eq!(outcome, sent(&missing));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, LOG, DOCUMENT, DONE]);
}

#[test]
fn nothing_new_is_asked_once_a_report_is_cancelled() {
    // Between two tries, and while an answer that would call for a new ticket is on its way.
    let slow_401 = || Some(Answer::Slow(Box::new(refusal(401, "ticket").unwrap())));
    let hang_up = || Some(Answer::HangUp);
    let answers: [fn() -> Option<Answer>; 2] = [hang_up, slow_401];
    for answer in answers {
        let app = App::new(move |route, _| match route {
            REPORT => answer(),
            _ => None,
        });
        let outcome = app.cancel_when(&["log"], "report", |app| app.server.count(REPORT) > 0);
        assert_eq!(outcome, json!({ "outcome": "cancelled" }));
        std::thread::sleep(Duration::from_millis(1500));
        assert_eq!(app.server.routes(), [TICKETS, REPORT]);
    }
}

#[test]
fn a_report_whose_answer_was_on_its_way_when_cancelled_counts() {
    let app = App::new(|route, _| match route {
        REPORT => Some(Answer::Slow(Box::new(all_well(route)))),
        _ => None,
    });
    let outcome = app.cancel_when(&["log"], "report", |app| app.server.count(REPORT) > 0);
    assert_eq!(outcome, sent(&[("log", "cancelled")]));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, DONE]);
}

#[test]
fn a_report_without_an_answer_is_sent_again_with_its_ticket_unless_it_changed() {
    for (what, tickets) in [(WHAT, 1), ("Something else", 2)] {
        let app = App::new(|route, nth| match (route, nth) {
            (REPORT, 1 | 2) => Some(Answer::HangUp),
            _ => None,
        });
        let failure = json!({ "reason": "no_connection" });
        assert_eq!(app.send(&["log"]), not_sent(failure));
        assert_eq!(app.server.routes(), [TICKETS, REPORT, REPORT]);
        assert_eq!(send(&app.w, &app.user, what, &["log"]), sent(&[]));
        assert_eq!(app.server.count(TICKETS), tickets, "{what}");
        assert_eq!(app.server.json(REPORT)["what"], what);

        app.send(&[]);
        assert_eq!(app.server.count(TICKETS), tickets + 1, "a new report");
    }
}

#[test]
fn a_backup_that_does_not_hold_the_file_as_it_was_opened_is_not_offered() {
    let app = App::new(|_, _| None);
    let backups = || {
        std::fs::read_dir(app.save.parent().unwrap())
            .unwrap()
            .count()
    };

    let other = app.save.with_file_name("other.sav");
    std::fs::copy(SAMPLE, &other).unwrap();
    open(&app.w, &app.save);
    app.edit(-140.0);
    let before = backups();
    let over_other = json!({ "path": other, "force": false, "acceptMismatches": true });
    app.save("save_as", over_other);
    assert_eq!(backups(), before + 1);
    assert_eq!(app.offered("backup"), None, "of the file saved over");

    open(&app.w, &app.save);
    app.edit(-130.0);
    std::fs::copy(SAMPLE, &app.save).unwrap();
    app.save("save", json!({ "force": true, "acceptMismatches": true }));
    assert_eq!(app.offered("backup"), None, "of what another program wrote");

    open(&app.w, &app.save);
    app.edit_and_save(-120.0);
    let backup = app.offered("backup").expect("a backup");
    let restore = json!({ "path": app.save, "backup": backup, "discard": true });
    invoke::<Value>(&app.w, "restore_backup", restore).expect("restore");
    assert_eq!(app.offered("backup"), None, "of what was restored over");
}

#[test]
fn copies_an_earlier_run_left_are_deleted_unless_another_run_may_be_sending_them() {
    let dir = tempfile::tempdir().unwrap();
    let start = || {
        let state = BugReportState::default();
        state.copy_to(dir.path().to_owned());
        state
    };
    let left = dir.path().join("left");
    let running = start();
    std::fs::write(&left, "a save").unwrap();
    let second = start();
    assert!(left.exists());
    drop(running);
    let third = start();
    assert!(left.exists(), "the second still runs");
    drop((second, third));
    let _fourth = start();
    assert!(!left.exists());
}

/// A ticket whose robot check is on the page at `url`.
fn checked(url: &str) -> Option<Answer> {
    Some(ticket(json!({ "check_url": url })))
}

#[test]
fn a_robot_check_is_done_in_the_browser_before_the_report_goes() {
    let app = App::new(|route, nth| match (route, nth) {
        (TICKETS, _) => checked("{base}/check/5e5e"),
        (READY, 1) => Some(Answer::Json(200, json!({ "ready": false }))),
        (READY, 2) => Some(Answer::HangUp),
        _ => None,
    });
    assert_eq!(app.send(&["log"]), sent(&[]));
    let routes = [TICKETS, READY, READY, READY, REPORT, LOG, DONE];
    assert_eq!(app.server.routes(), routes);
    let page = app.server.base.join("check/5e5e").unwrap().to_string();
    assert_eq!(*app.browsed.lock().unwrap(), [page]);
    assert_eq!(app.phases("waiting_for_check").len(), 1);
    assert!(!app.log().contains("5e5e"));
}

#[test]
fn a_report_cancelled_during_the_robot_check_is_not_sent() {
    let app = App::new(|route, _| match route {
        TICKETS => checked("{base}/check/5e5e"),
        READY => Some(Answer::Json(200, json!({ "ready": false }))),
        _ => None,
    });
    let outcome = app.cancel_when(&["log"], "check", |app| {
        !app.phases("waiting_for_check").is_empty()
    });
    assert_eq!(outcome, json!({ "outcome": "cancelled" }));
    assert_eq!(app.server.count(REPORT), 0);
}

#[test]
fn a_robot_check_on_another_host_is_not_opened() {
    for page in ["https://example.com/check/5e5e", "file:///C:/a.exe", ""] {
        let app = App::new(move |route, _| match route {
            TICKETS => checked(page),
            _ => None,
        });
        let failure = json!({ "reason": "server_error" });
        assert_eq!(app.send(&["log"]), not_sent(failure), "{page}");
        assert!(app.browsed.lock().unwrap().is_empty(), "{page}");
        assert_eq!(app.server.routes(), [TICKETS], "{page}");
    }
}

#[test]
fn files_over_what_the_server_takes_stay_behind_but_never_the_logs() {
    let sample = std::fs::metadata(SAMPLE).unwrap().len();
    let too_large = |kinds: &[&'static str]| {
        let missing: Vec<_> = kinds.iter().map(|&kind| (kind, "too_large")).collect();
        sent(&missing)
    };
    for (room, outcome, last) in [
        (sample * 3 / 2, too_large(&["backup"]), DOCUMENT),
        (1, too_large(&["document", "backup"]), GAME_LOG),
    ] {
        let app = App::new(move |route, _| match route {
            TICKETS => Some(ticket(json!({ "max_total_bytes": room }))),
            _ => None,
        });
        assert_eq!(app.send(&EVERY_FILE), outcome);
        let routes = app.server.routes();
        assert_eq!(routes[routes.len() - 2], last);
        assert_eq!(app.server.count(PREVIOUS_LOG), 1);
    }

    let app = App::new(|route, _| match route {
        TICKETS => Some(ticket(json!({ "max_total_bytes": 0, "files": false }))),
        _ => None,
    });
    let missing = [("log", "server_full"), ("document", "server_full")];
    assert_eq!(app.send(&["log", "document"]), sent(&missing));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, DONE]);
}
