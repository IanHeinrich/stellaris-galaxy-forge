use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{Form, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use forge_reports::config::Config;
use forge_reports::{Server, clock};
use serde::Deserialize;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub const ADDRESS: &str = "203.0.113.77";
pub const TOKEN: &str = "github-token-value";
pub const TURNSTILE_SECRET: &str = "turnstile-secret-value";
pub const KB: usize = 1024;

/// 2026-12-22 12:00 UTC
pub const NOON: u64 = 1_797_940_800;
pub const MINUTE: u64 = 60;
pub const HOUR: u64 = 60 * MINUTE;
pub const DAY: u64 = 24 * HOUR;

#[derive(Clone, Copy, PartialEq)]
pub enum GitHubMode {
    Up,
    Down,
    /// Makes the issue and answers with an error.
    LosesAnswer,
    /// Answers with this status and Retry-After.
    Refuses(u16, Option<u64>),
    /// Never answers.
    Hangs,
}

#[derive(Clone)]
pub struct Issue {
    pub title: String,
    pub body: String,
    created_at: String,
}

/// GitHub and Turnstile in one.
pub struct Outside {
    pub mode: GitHubMode,
    pub issues: Vec<Issue>,
    pub tries: usize,
    /// The issue with this in its title gets a 422.
    pub poison: Option<String>,
    pub last_try: Option<Instant>,
    pub shortest_gap: Duration,
    pub human: bool,
    pub hostname: &'static str,
    now: Arc<AtomicU64>,
}

type SharedOutside = Arc<Mutex<Outside>>;

async fn outside(now: Arc<AtomicU64>) -> (SocketAddr, SharedOutside) {
    let shared = Arc::new(Mutex::new(Outside {
        mode: GitHubMode::Up,
        issues: Vec::new(),
        tries: 0,
        poison: None,
        last_try: None,
        shortest_gap: Duration::MAX,
        human: true,
        hostname: "localhost",
        now,
    }));
    let router = Router::new()
        .route(
            "/repos/someone/private/issues",
            post(make_issue).get(list_issues),
        )
        .route("/siteverify", post(siteverify))
        .with_state(shared.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await });
    (address, shared)
}

#[derive(Deserialize)]
struct NewIssue {
    title: String,
    body: String,
}

async fn make_issue(
    State(outside): State<SharedOutside>,
    headers: HeaderMap,
    Json(issue): Json<NewIssue>,
) -> Response {
    assert_eq!(headers["authorization"], format!("Bearer {TOKEN}"));
    let mode = {
        let mut outside = outside.lock().unwrap();
        outside.tries += 1;
        if let Some(last) = outside.last_try.replace(Instant::now()) {
            outside.shortest_gap = outside.shortest_gap.min(last.elapsed());
        }
        outside.mode
    };
    match mode {
        GitHubMode::Up | GitHubMode::LosesAnswer => {}
        GitHubMode::Down => return StatusCode::BAD_GATEWAY.into_response(),
        GitHubMode::Refuses(status, retry_after) => {
            let mut answer = StatusCode::from_u16(status).unwrap().into_response();
            if let Some(wait) = retry_after {
                answer.headers_mut().insert("retry-after", wait.into());
            }
            return answer;
        }
        GitHubMode::Hangs => std::future::pending::<()>().await,
    }
    let mut outside = outside.lock().unwrap();
    if let Some(poison) = &outside.poison
        && issue.title.contains(poison)
    {
        return StatusCode::UNPROCESSABLE_ENTITY.into_response();
    }
    let created_at = clock::stamp(outside.now.load(Ordering::SeqCst));
    outside.issues.push(Issue {
        title: issue.title,
        body: issue.body,
        created_at,
    });
    match outside.mode {
        GitHubMode::LosesAnswer => StatusCode::BAD_GATEWAY.into_response(),
        _ => {
            let answer = Json(json!({ "number": outside.issues.len() }));
            (StatusCode::CREATED, answer).into_response()
        }
    }
}

#[derive(Deserialize)]
struct Page {
    per_page: usize,
    page: usize,
}

async fn list_issues(State(outside): State<SharedOutside>, Query(page): Query<Page>) -> Response {
    let outside = outside.lock().unwrap();
    if !matches!(outside.mode, GitHubMode::Up | GitHubMode::LosesAnswer) {
        return StatusCode::BAD_GATEWAY.into_response();
    }
    let numbered = outside.issues.iter().enumerate().rev();
    let listed: Vec<Value> = numbered
        .skip((page.page - 1) * page.per_page)
        .take(page.per_page)
        .map(|(at, issue)| {
            json!({ "number": at + 1, "title": issue.title, "created_at": issue.created_at })
        })
        .collect();
    Json(listed).into_response()
}

#[derive(Deserialize)]
struct Verify {
    secret: String,
    response: String,
}

async fn siteverify(
    State(outside): State<SharedOutside>,
    Form(verify): Form<Verify>,
) -> Json<Value> {
    assert_eq!(verify.secret, TURNSTILE_SECRET);
    let outside = outside.lock().unwrap();
    let success = outside.human && verify.response == "browser-token";
    Json(json!({ "success": success, "hostname": outside.hostname }))
}

pub struct Setup {
    settings: Vec<(&'static str, String)>,
    change: Box<dyn Fn(&mut Config) + Send>,
}

impl Setup {
    pub fn new() -> Self {
        Self {
            settings: Vec::new(),
            change: Box::new(|_| {}),
        }
    }

    pub fn set(mut self, name: &'static str, value: &str) -> Self {
        self.settings.push((name, value.to_owned()));
        self
    }

    pub fn robot_check(self) -> Self {
        self.set("ROBOT_CHECK", "true")
            .set("PUBLIC_URL", "http://localhost:9999")
            .set("TURNSTILE_SITE_KEY", "site-key")
            .set("TURNSTILE_SECRET", TURNSTILE_SECRET)
    }

    pub fn change(mut self, change: impl Fn(&mut Config) + Send + 'static) -> Self {
        self.change = Box::new(change);
        self
    }

    pub async fn start(self) -> Host {
        let now = Arc::new(AtomicU64::new(NOON));
        let (outside_address, outside) = outside(now.clone()).await;
        let data = TempDir::new().unwrap();
        let server = self.server(data.path(), outside_address, &now).await;
        Host {
            setup: self,
            server,
            data,
            now,
            outside_address,
            outside,
            http: reqwest::Client::new(),
        }
    }

    async fn server(&self, data: &Path, outside: SocketAddr, now: &Arc<AtomicU64>) -> Server {
        let mut settings: Vec<(&str, String)> = vec![
            ("LISTEN", "127.0.0.1:0".into()),
            ("DATA_DIR", data.to_str().unwrap().into()),
            ("GITHUB_REPO", "someone/private".into()),
            ("GITHUB_TOKEN", TOKEN.into()),
            ("GITHUB_API_URL", format!("http://{outside}")),
            (
                "TURNSTILE_VERIFY_URL",
                format!("http://{outside}/siteverify"),
            ),
            ("MIN_FREE_DISK_MB", "0".into()),
        ];
        settings.extend(self.settings.iter().cloned());
        let read = Config::read(|name| {
            let set = settings.iter().rev().find(|(set, _)| *set == name);
            set.map(|(_, value)| value.clone())
        });
        let mut config = read.unwrap_or_else(|problem| panic!("{problem}"));
        config.tick = Duration::from_millis(10);
        config.issue_gap = Duration::ZERO;
        (self.change)(&mut config);
        let now = now.clone();
        Server::start(config, Arc::new(move || now.load(Ordering::SeqCst)))
            .await
            .unwrap_or_else(|problem| panic!("{problem}"))
    }
}

pub struct Host {
    setup: Setup,
    server: Server,
    data: TempDir,
    now: Arc<AtomicU64>,
    outside_address: SocketAddr,
    pub outside: SharedOutside,
    http: reqwest::Client,
}

pub struct Answer {
    pub status: u16,
    pub headers: HeaderMap,
    pub text: String,
}

impl Answer {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or_else(|_| panic!("not JSON: {}", self.text))
    }

    pub fn error(&self) -> (u16, String) {
        let code = self.json()["error"].as_str().unwrap_or("none").to_owned();
        (self.status, code)
    }

    /// The seconds to wait, which the header and the body must agree on.
    pub fn retry_after(&self) -> u64 {
        let seconds = self.json()["retry_after"].as_u64().unwrap();
        assert_eq!(self.headers["retry-after"], seconds.to_string());
        seconds
    }
}

pub fn error(status: u16, code: &str) -> (u16, String) {
    (status, code.to_owned())
}

pub fn report() -> Value {
    json!({
        "what": "The map is blank after I move a system",
        "before": "Moved Sol",
        "place": "app",
        "contact": "someone@example.com",
        "report": "Galaxy Forge 0.31.2\nWindows 11",
        "language": "en",
        "app_version": "0.31.2",
    })
}

pub fn report_with(field: &str, value: impl Into<Value>) -> Value {
    let mut report = report();
    report[field] = value.into();
    report
}

impl Host {
    pub async fn start() -> Self {
        Setup::new().start().await
    }

    /// Stops the server and starts another on the same folder.
    pub async fn restart(self) -> Self {
        self.restart_as(|setup| setup).await
    }

    pub async fn restart_as(self, change: impl FnOnce(Setup) -> Setup) -> Self {
        self.server.stop().await;
        let setup = change(self.setup);
        let server = setup
            .server(self.data.path(), self.outside_address, &self.now)
            .await;
        Self {
            setup,
            server,
            ..self
        }
    }

    pub fn pass(&self, seconds: u64) {
        self.now.fetch_add(seconds, Ordering::SeqCst);
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.server.address)
    }

    pub fn request(&self, method: &str, path: &str) -> reqwest::RequestBuilder {
        self.http
            .request(method.parse().unwrap(), self.url(path))
            .header("X-Client-IP", ADDRESS)
    }

    pub async fn send(&self, request: reqwest::RequestBuilder) -> Answer {
        let answer = request.send().await.unwrap();
        Answer {
            status: answer.status().as_u16(),
            headers: answer.headers().clone(),
            text: answer.text().await.unwrap(),
        }
    }

    pub async fn ask_ticket_from(&self, address: &str) -> Answer {
        let request = self
            .http
            .post(self.url("/v1/tickets"))
            .header("X-Client-IP", address)
            .json(&json!({ "app_version": "0.31.2" }));
        self.send(request).await
    }

    pub async fn ask_ticket(&self) -> Answer {
        self.ask_ticket_from(ADDRESS).await
    }

    pub async fn ticket(&self) -> String {
        let answer = self.ask_ticket().await;
        assert_eq!(answer.status, 200, "{}", answer.text);
        answer.json()["ticket"].as_str().unwrap().to_owned()
    }

    pub async fn send_report(&self, ticket: &str, report: &Value) -> Answer {
        self.send_report_from(ADDRESS, ticket, report).await
    }

    pub async fn send_report_from(&self, address: &str, ticket: &str, report: &Value) -> Answer {
        let request = self
            .http
            .post(self.url("/v1/report"))
            .header("X-Client-IP", address);
        self.send(request.bearer_auth(ticket).json(report)).await
    }

    /// Asks for a ticket and sends a report with it. The answer is the first refusal, if any.
    pub async fn report_from(&self, address: &str) -> Answer {
        let answer = self.ask_ticket_from(address).await;
        if answer.status != 200 {
            return answer;
        }
        let ticket = answer.json()["ticket"].as_str().unwrap().to_owned();
        self.send_report_from(address, &ticket, &report()).await
    }

    /// Starts a request whose body never comes.
    pub async fn stall(&self, address: &str, path: &str) -> TcpStream {
        let mut stream = TcpStream::connect(self.server.address).await.unwrap();
        let head = format!(
            "POST {path} HTTP/1.1\r\nHost: localhost\r\nX-Client-IP: {address}\r\n\
             Content-Type: application/json\r\nContent-Length: 50\r\n\r\n{{"
        );
        stream.write_all(head.as_bytes()).await.unwrap();
        stream
    }

    /// Sends a report with a ticket of its own.
    pub async fn new_report(&self, report: &Value) -> (String, String) {
        self.new_report_with(ADDRESS, report).await
    }

    pub async fn new_report_from(&self, address: &str) -> (String, String) {
        self.new_report_with(address, &report()).await
    }

    async fn new_report_with(&self, address: &str, report: &Value) -> (String, String) {
        let answer = self.ask_ticket_from(address).await;
        assert_eq!(answer.status, 200, "{}", answer.text);
        let ticket = answer.json()["ticket"].as_str().unwrap().to_owned();
        let answer = self.send_report_from(address, &ticket, report).await;
        assert_eq!(answer.status, 201, "{}", answer.text);
        let number = answer.json()["number"].as_str().unwrap().to_owned();
        (ticket, number)
    }

    pub async fn send_file(&self, ticket: &str, kind: &str, bytes: Vec<u8>) -> Answer {
        let request = self.request("PUT", &format!("/v1/report/files/{kind}"));
        self.send(request.bearer_auth(ticket).body(bytes)).await
    }

    pub async fn done(&self, ticket: &str) -> Answer {
        let request = self.request("POST", "/v1/report/done");
        self.send(request.bearer_auth(ticket)).await
    }

    pub async fn room(&self) -> u64 {
        // An address of its own, so that asking doesn't use up the test's limits.
        let answer = self.ask_ticket_from("198.51.100.1").await.json();
        let room = answer["max_total_bytes"].as_u64().unwrap();
        assert_eq!(answer["files"], room > 0);
        room
    }

    /// Opens an upload by hand, to send its body in pieces or not to its end.
    pub async fn open_upload(&self, ticket: &str, kind: &str, length: &str) -> TcpStream {
        let mut stream = TcpStream::connect(self.server.address).await.unwrap();
        let head = format!(
            "PUT /v1/report/files/{kind} HTTP/1.1\r\nHost: localhost\r\nX-Client-IP: {ADDRESS}\r\n\
             Authorization: Bearer {ticket}\r\n{length}\r\n\r\n"
        );
        stream.write_all(head.as_bytes()).await.unwrap();
        stream
    }

    pub fn data(&self) -> &Path {
        self.data.path()
    }

    pub fn folder(&self, number: &str) -> PathBuf {
        let folders = fs::read_dir(self.data()).unwrap();
        folders
            .map(|entry| entry.unwrap().path())
            .find(|path| path.to_str().unwrap().ends_with(number))
            .unwrap_or_else(|| panic!("no folder for {number}"))
    }

    pub fn folders(&self) -> usize {
        fs::read_dir(self.data()).unwrap().count()
    }

    pub fn file_names(&self, number: &str) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.folder(number))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    pub fn issues(&self) -> Vec<Issue> {
        self.outside.lock().unwrap().issues.clone()
    }

    pub async fn wait_for_issues(&self, count: usize) -> Vec<Issue> {
        until("the issues", || self.issues().len() >= count).await;
        self.settle().await;
        let issues = self.issues();
        assert_eq!(issues.len(), count);
        issues
    }

    /// Long enough for the background task to look for work several times.
    pub async fn settle(&self) {
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
}

pub async fn until(what: &str, done: impl Fn() -> bool) {
    for _ in 0..1000 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("waited too long for {what}");
}

/// The status and the body of a hand-made request's answer.
pub async fn read_answer(stream: &mut TcpStream) -> (u16, String) {
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).await.unwrap();
    let text = String::from_utf8(bytes).unwrap();
    let status = text.split(' ').nth(1).unwrap().parse().unwrap();
    let body = text.split_once("\r\n\r\n").unwrap().1.to_owned();
    (status, body)
}

pub async fn health(host: &Host) -> u16 {
    reqwest::get(host.url("/health"))
        .await
        .unwrap()
        .status()
        .as_u16()
}
