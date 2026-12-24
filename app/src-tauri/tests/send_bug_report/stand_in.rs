//! The stand-in for the report server, and the app of a player who sends it a report.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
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

pub const TICKET: &str = "ticket-5e5e";
pub const CONTACT: &str = "ann@example.com";
pub const WHAT: &str = "The map went blank";
pub const NUMBER: &str = "GF-ACDEFG";
pub const TICKETS: &str = "POST /v1/tickets";
pub const READY: &str = "GET /v1/tickets/current";
pub const REPORT: &str = "POST /v1/report";
pub const DONE: &str = "POST /v1/report/done";
pub const LOG: &str = "PUT /v1/report/files/log";
pub const PREVIOUS_LOG: &str = "PUT /v1/report/files/previous-log";
pub const GAME_LOG: &str = "PUT /v1/report/files/game-log";
pub const DOCUMENT: &str = "PUT /v1/report/files/document";
pub const BACKUP: &str = "PUT /v1/report/files/backup";
pub const EVERY_FILE: [&str; 5] = ["log", "previous-log", "game-log", "document", "backup"];

/// The second of a wait between two requests.
pub const SHORT: Duration = Duration::from_millis(10);

pub enum Answer {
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

pub struct Request {
    /// The method and the path.
    pub route: String,
    pub head: String,
    pub body: Vec<u8>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.head.lines().find_map(|line| {
            let (key, value) = line.split_once(": ")?;
            key.eq_ignore_ascii_case(name).then_some(value.trim_end())
        })
    }
}

/// How the stand-in answers the nth request for a route, counted from 1; `None` answers as the
/// server does when all is well.
pub type Script = dyn Fn(&str, usize) -> Option<Answer> + Send + Sync;

/// Stands in for the report server.
pub struct Server {
    pub base: Url,
    pub requests: Arc<Mutex<Vec<Request>>>,
    script: Arc<Script>,
    address: SocketAddr,
    accepting: Mutex<Option<Accepting>>,
}

struct Accepting {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl Server {
    pub fn start(script: Arc<Script>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let address = listener.local_addr().unwrap();
        let server = Self {
            base: Url::parse(&format!("http://{address}")).unwrap(),
            requests: Arc::default(),
            script,
            address,
            accepting: Mutex::default(),
        };
        server.accept_on(listener);
        server
    }

    fn accept_on(&self, listener: TcpListener) {
        let (script, seen) = (Arc::clone(&self.script), Arc::clone(&self.requests));
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let thread = std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if stopped.load(Ordering::SeqCst) {
                    return;
                }
                let (script, seen) = (Arc::clone(&script), Arc::clone(&seen));
                std::thread::spawn(move || serve(stream, &*script, &seen));
            }
        });
        *self.accepting.lock().unwrap() = Some(Accepting { stop, thread });
    }

    /// Take no connection until [`Self::accept_again`]. On Windows one asked for meanwhile keeps
    /// trying for two seconds; elsewhere it is refused.
    pub fn stop_accepting(&self) {
        let accepting = self.accepting.lock().unwrap().take().expect("accepting");
        accepting.stop.store(true, Ordering::SeqCst);
        TcpStream::connect(self.address).expect("wake the listener");
        accepting.thread.join().unwrap();
    }

    pub fn accept_again(&self) {
        self.accept_on(TcpListener::bind(self.address).expect("the same port"));
    }

    pub fn routes(&self) -> Vec<String> {
        let requests = self.requests.lock().unwrap();
        requests.iter().map(|r| r.route.clone()).collect()
    }

    pub fn count(&self, route: &str) -> usize {
        self.routes().iter().filter(|r| *r == route).count()
    }

    pub fn body(&self, route: &str) -> Vec<u8> {
        let requests = self.requests.lock().unwrap();
        let request = requests.iter().rfind(|r| r.route == route);
        request.expect("such a request").body.clone()
    }

    pub fn json(&self, route: &str) -> Value {
        serde_json::from_slice(&self.body(route)).expect("JSON")
    }
}

/// Take one request and answer it. The connection isn't used again.
pub fn serve(stream: TcpStream, script: &Script, seen: &Mutex<Vec<Request>>) {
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
pub fn all_well(route: &str) -> Answer {
    match route {
        TICKETS => ticket(json!({})),
        READY => Answer::Json(200, json!({ "ready": true, "news": 1 })),
        REPORT => Answer::Json(201, json!({ "number": NUMBER, "news": 1 })),
        DONE => Answer::Json(200, json!({})),
        _ => Answer::Json(201, json!({})),
    }
}

/// A ticket, with the fields of `other` in place of the usual ones.
pub fn ticket(other: Value) -> Answer {
    let mut ticket = json!({
        "ticket": TICKET, "max_total_bytes": 60_000_000, "files": true, "check_url": null,
        "news": { "a": 1 },
    });
    let fields = ticket.as_object_mut().unwrap();
    fields.extend(other.as_object().unwrap().clone());
    Answer::Json(200, ticket)
}

pub fn refusal(status: u16, code: &str) -> Option<Answer> {
    Some(Answer::Json(status, json!({ "error": code })))
}

/// The app of a player with a save open, edited and saved over, and logs to send.
pub struct App {
    pub w: WebviewWindow<MockRuntime>,
    pub server: Server,
    /// The pages opened in the browser.
    pub browsed: Arc<Mutex<Vec<String>>>,
    pub phases: Arc<Mutex<Vec<Value>>>,
    pub logs: PathBuf,
    pub save: PathBuf,
    pub user: PathBuf,
    pub dir: TempDir,
}

impl App {
    pub fn new(script: impl Fn(&str, usize) -> Option<Answer> + Send + Sync + 'static) -> Self {
        Self::waiting(SHORT, script)
    }

    /// An app whose waits between two requests are as long as `second` makes them.
    pub fn waiting(
        second: Duration,
        script: impl Fn(&str, usize) -> Option<Answer> + Send + Sync + 'static,
    ) -> Self {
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
            second,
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

    pub fn edit_and_save(&self, x: f64) {
        self.edit(x);
        self.save("save", json!({ "force": false, "acceptMismatches": true }));
    }

    pub fn edit(&self, x: f64) {
        let op = json!({ "op": { "type": "MoveSystem", "system": 0, "x": x, "y": 60.0 } });
        invoke::<EditResult>(&self.w, "apply_op", op).expect("move");
    }

    pub fn save(&self, command: &str, args: Value) {
        let saved: SaveReply = invoke(&self.w, command, args).expect("save");
        assert!(matches!(saved, SaveReply::Saved(_)));
    }

    pub fn files(&self) -> Vec<Value> {
        let folders = json!({ "userDir": self.user });
        invoke(&self.w, "bug_report_files", folders).expect("the files")
    }

    /// The path of the file offered as `kind`, which is in the folder of the save or of the logs.
    pub fn offered(&self, kind: &str) -> Option<PathBuf> {
        let files = self.files();
        let file = files.iter().find(|file| file["kind"] == kind)?;
        let name = file["name"].as_str().unwrap();
        let folders = [self.save.parent().unwrap(), &self.logs];
        let path = folders.map(|folder| folder.join(name));
        let path = path.into_iter().find(|path| path.exists());
        Some(path.expect("the file is there"))
    }

    pub fn send(&self, files: &[&str]) -> Value {
        send(&self.w, &self.user, WHAT, files)
    }

    pub fn log(&self) -> String {
        let logs = std::fs::read_dir(&self.logs).unwrap();
        let logs = logs.map(|file| std::fs::read_to_string(file.unwrap().path()));
        logs.map(Result::unwrap_or_default).collect()
    }

    pub fn phases(&self, phase: &str) -> Vec<Value> {
        let told = self.phases.lock().unwrap();
        let such = told.iter().filter(|told| told["phase"] == phase);
        such.cloned().collect()
    }

    pub fn wait_for(&self, what: &str, there: impl Fn(&Self) -> bool) {
        let started = Instant::now();
        while !there(self) {
            assert!(started.elapsed() < Duration::from_secs(10), "no {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Cancel once `there`; how the report sending `files` ended, which it does soon.
    pub fn cancel_when(&self, files: &[&str], what: &str, there: impl Fn(&Self) -> bool) -> Value {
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

pub fn form(what: &str, files: &[&str]) -> Value {
    json!({
        "what": what, "before": " ", "place": "game", "contact": CONTACT,
        "report": "- Galaxy Forge 1.0\n", "language": "en", "files": files,
    })
}

pub fn send(w: &WebviewWindow<MockRuntime>, user: &Path, what: &str, files: &[&str]) -> Value {
    let args = json!({ "form": form(what, files), "userDir": user });
    invoke(w, "send_bug_report", args).expect("an outcome")
}

pub fn sent(missing: &[(&str, &str)]) -> Value {
    let missing = missing
        .iter()
        .map(|(kind, reason)| json!({ "kind": kind, "reason": reason }));
    json!({ "outcome": "sent", "number": NUMBER, "missing": missing.collect::<Vec<_>>() })
}

pub fn not_sent(failure: Value) -> Value {
    json!({ "outcome": "not_sent", "failure": failure })
}
