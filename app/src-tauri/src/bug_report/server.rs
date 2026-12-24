//! What the report server is asked, and what it can answer. The server may grow, so an answer's
//! unknown fields are passed over and an unknown code goes by its status.

use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
use std::{fmt, io};

use bytes::Bytes;
use http_body::{Frame, SizeHint};
use reqwest::header::{CONTENT_TYPE, RETRY_AFTER};
use reqwest::{Body, Method, RequestBuilder};
use serde_json::{Value, json};
use tauri::Url;

use crate::views::{BugReportFailure, BugReportFileKind as Kind, BugReportOutcome, MissingReason};
use crate::web;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a request without a file may take.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// The largest answer read, counted as it arrives.
const MAX_ANSWER: usize = 64 * 1024;
/// The longest wait, in seconds, before something is tried again.
const MAX_PAUSE: u32 = 10;
/// How often something is tried, and how often when the server only says it is busy.
const TRIES: u32 = 2;
const BUSY_TRIES: u32 = 3;

pub struct Server {
    client: reqwest::Client,
    base: Url,
}

/// How long the server keeps a ticket, and how much sooner it may be gone by the app's clock.
const TICKET_LIFE: Duration = Duration::from_secs(30 * 60);
const TICKET_MARGIN: Duration = Duration::from_secs(60);

/// Leave to send one report. Whoever has the id can use it, so it is never logged.
pub struct Ticket {
    id: String,
    since: Instant,
    /// The page of the robot check, when the server wants one.
    pub check_url: Option<String>,
    /// How many bytes of files the server can take.
    pub room: u64,
}

impl Ticket {
    /// Whether the server should still know it.
    pub fn is_fresh(&self) -> bool {
        self.since.elapsed() < TICKET_LIFE - TICKET_MARGIN
    }
}

/// Why something was not done.
#[derive(Debug, Clone, PartialEq)]
pub enum Trouble {
    NoAnswer,
    Refused {
        status: u16,
        /// Empty when the answer had none.
        code: String,
        retry_after: Option<u32>,
    },
    /// An answer without what it must hold.
    Unreadable,
    /// A page for the robot check that is not the server's own.
    StrangeCheck,
    NoBrowser,
    CheckNotFinished,
    /// The player cancelled.
    Cancelled,
    /// The copy of a file could not be read.
    NoFile,
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAnswer => f.write_str("no answer"),
            Self::Refused { status, code, .. } if code.is_empty() => {
                write!(f, "refused with {status}")
            }
            Self::Refused { status, code, .. } => write!(f, "refused with {status} {code}"),
            Self::Unreadable => f.write_str("an answer that can't be read"),
            Self::StrangeCheck => f.write_str("a robot check on another host"),
            Self::NoBrowser => f.write_str("the browser didn't open"),
            Self::CheckNotFinished => f.write_str("the robot check wasn't finished"),
            Self::Cancelled => f.write_str("cancelled"),
            Self::NoFile => f.write_str("the file can't be read"),
        }
    }
}

impl Trouble {
    pub fn is_lost_ticket(&self) -> bool {
        matches!(self, Self::Refused { status: 401, .. })
    }

    /// How many seconds to wait before asking the same again after `tries`; `None` when that is no
    /// use.
    pub fn pause(&self, tries: u32) -> Option<u32> {
        let (most, wait) = match self {
            Self::NoAnswer => (TRIES, 1),
            Self::Refused {
                status: 408 | 500..,
                code,
                retry_after,
            } => match code.as_str() {
                "closed" | "files_full" => return None,
                "busy" => (BUSY_TRIES, retry_after.unwrap_or(1).min(MAX_PAUSE)),
                _ => (TRIES, retry_after.unwrap_or(1)),
            },
            _ => return None,
        };
        (tries < most && wait <= MAX_PAUSE).then_some(wait)
    }

    /// How the report ended, when this kept it back.
    pub fn outcome(&self) -> BugReportOutcome {
        let failure = match self {
            Self::Cancelled => return BugReportOutcome::Cancelled,
            Self::NoAnswer => BugReportFailure::NoConnection,
            Self::CheckNotFinished => BugReportFailure::CheckNotFinished,
            Self::Refused {
                status,
                code,
                retry_after,
            } => {
                let retry_after = *retry_after;
                match (code.as_str(), status) {
                    ("closed", _) => BugReportFailure::Closed,
                    ("too_many_requests" | "too_many_tries", _) => {
                        BugReportFailure::TooManyReports { retry_after }
                    }
                    // The limits for everyone, and what a proxy says with no code.
                    (_, 429 | 502..=504) => BugReportFailure::Unavailable { retry_after },
                    _ => BugReportFailure::ServerError,
                }
            }
            Self::Unreadable | Self::StrangeCheck | Self::NoBrowser | Self::NoFile => {
                BugReportFailure::ServerError
            }
        };
        BugReportOutcome::NotSent { failure }
    }

    /// What to tell the player when it kept one file back.
    pub fn missing(&self) -> MissingReason {
        match self {
            Self::Refused { code, .. } if code == "files_full" => MissingReason::ServerFull,
            Self::Refused { status: 413, .. } => MissingReason::TooLarge,
            Self::Cancelled => MissingReason::Cancelled,
            _ => MissingReason::Failed,
        }
    }
}

impl Server {
    pub fn at(base: &Url) -> reqwest::Result<Self> {
        let client = web::client()
            // Only a stand-in for the server is on plain HTTP.
            .https_only(base.scheme() == "https")
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(CONNECT_TIMEOUT)
            .build()?;
        Ok(Self {
            client,
            base: base.clone(),
        })
    }

    pub async fn ticket(&self, app_version: &str) -> Result<Ticket, Trouble> {
        let body = json!({ "app_version": app_version }).to_string();
        let request = self.request(Method::POST, "v1/tickets");
        let answer = short(request, body).await?;
        let id = answer["ticket"].as_str().ok_or(Trouble::Unreadable)?;
        let takes_files = answer["files"].as_bool().unwrap_or(true);
        Ok(Ticket {
            id: id.to_owned(),
            since: Instant::now(),
            check_url: match &answer["check_url"] {
                Value::Null => None,
                url => Some(url.as_str().unwrap_or_default().to_owned()),
            },
            room: match takes_files {
                true => answer["max_total_bytes"].as_u64().unwrap_or(u64::MAX),
                false => 0,
            },
        })
    }

    /// Whether the robot check of `ticket` is done.
    pub async fn is_ready(&self, ticket: &Ticket) -> Result<bool, Trouble> {
        let request = self.request(Method::GET, "v1/tickets/current");
        let answer = short(request.bearer_auth(&ticket.id), "").await?;
        Ok(answer["ready"].as_bool().unwrap_or(false))
    }

    /// Send the report's text and return its number. Asked again with the same ticket, the server
    /// keeps the report it has.
    pub async fn report(&self, ticket: &Ticket, text: Text) -> Result<String, Trouble> {
        let request = self.request(Method::POST, "v1/report");
        let request = request
            .bearer_auth(&ticket.id)
            .header(CONTENT_TYPE, "application/json")
            .body(Body::wrap(text))
            .timeout(REQUEST_TIMEOUT);
        let answer = answer(request).await?;
        let number = answer["number"].as_str().ok_or(Trouble::Unreadable)?;
        Ok(number.to_owned())
    }

    /// Send a file, however long it takes.
    pub async fn file(&self, ticket: &Ticket, kind: Kind, body: Body) -> Result<(), Trouble> {
        let path = format!("v1/report/files/{}", segment(kind));
        let request = self.request(Method::PUT, &path).bearer_auth(&ticket.id);
        match answer(request.body(body)).await {
            // The answer to an earlier try was lost.
            Err(Trouble::Refused { code, .. }) if code == "already_sent" => Ok(()),
            answered => answered.map(|_| ()),
        }
    }

    pub async fn done(&self, ticket: &Ticket) -> Result<(), Trouble> {
        let request = self.request(Method::POST, "v1/report/done");
        short(request.bearer_auth(&ticket.id), "").await.map(|_| ())
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let mut url = self.base.clone();
        url.set_path(path);
        self.client.request(method, url)
    }
}

/// Leave for a text to go out, which only the first to ask for it gets: the connection, once it
/// is open, or a cancel.
#[derive(Clone, Default)]
pub struct Leave(Arc<AtomicBool>);

impl Leave {
    pub fn take(&self) -> bool {
        !self.0.swap(true, Ordering::SeqCst)
    }
}

/// The report's text as a request's body, which goes out only with its [`Leave`].
pub struct Text {
    text: Option<Bytes>,
    leave: Leave,
}

impl Text {
    pub fn new(text: &str, leave: Leave) -> Self {
        Self {
            text: Some(Bytes::copy_from_slice(text.as_bytes())),
            leave,
        }
    }
}

impl http_body::Body for Text {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Option<io::Result<Frame<Bytes>>>> {
        Poll::Ready(self.text.take().map(|text| match self.leave.take() {
            true => Ok(Frame::data(text)),
            false => Err(io::Error::other("cancelled")),
        }))
    }

    fn is_end_stream(&self) -> bool {
        self.text.is_none()
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(self.text.as_ref().map_or(0, |text| text.len() as u64))
    }
}

pub fn segment(kind: Kind) -> &'static str {
    match kind {
        Kind::Log => "log",
        Kind::PreviousLog => "previous-log",
        Kind::Document => "document",
        Kind::Backup => "backup",
        Kind::GameLog => "game-log",
    }
}

/// The page of the robot check at `url`, if it is one of the server at `base`.
pub fn own_page(base: &Url, url: &str) -> Option<Url> {
    let page = Url::parse(url).ok()?;
    // A `blob:` URL has the origin of the page in it.
    let own = page.scheme() == base.scheme()
        && page.origin() == base.origin()
        && page.username().is_empty()
        && page.password().is_none();
    own.then_some(page)
}

/// The answer to a request with no file. `body` is JSON, or empty.
async fn short(request: RequestBuilder, body: impl Into<String>) -> Result<Value, Trouble> {
    let body = body.into();
    let request = match body.is_empty() {
        true => request,
        false => request.header(CONTENT_TYPE, "application/json").body(body),
    };
    answer(request.timeout(REQUEST_TIMEOUT)).await
}

async fn answer(request: RequestBuilder) -> Result<Value, Trouble> {
    let no_answer = |_| Trouble::NoAnswer;
    let mut response = request.send().await.map_err(no_answer)?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(no_answer)? {
        if body.len() + chunk.len() > MAX_ANSWER {
            break;
        }
        body.extend_from_slice(&chunk);
    }
    // A proxy in front of the server answers in HTML.
    let answer: Value = serde_json::from_slice(&body).unwrap_or_default();
    if response.status().is_success() {
        return Ok(answer);
    }
    let code = answer["error"].as_str().unwrap_or_default().chars();
    let header = response.headers().get(RETRY_AFTER);
    let header = header.and_then(|value| value.to_str().ok()?.parse().ok());
    Err(Trouble::Refused {
        status: response.status().as_u16(),
        code: code
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .take(40)
            .collect(),
        retry_after: answer["retry_after"]
            .as_u64()
            .or(header)
            .map(|seconds| u32::try_from(seconds).unwrap_or(u32::MAX)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_page_of_the_server_itself_is_opened() {
        let base = Url::parse(super::super::URL).unwrap();
        let own = |url: &str| own_page(&base, url).is_some();
        assert!(own("https://forge-reports.heinrich.dev/check/0a1b"));
        for other in [
            "http://forge-reports.heinrich.dev/check/0a1b",
            "https://forge-reports.heinrich.dev:8443/check/0a1b",
            "https://forge-reports.heinrich.dev.example.com/check",
            "https://forge-reports.heinrich.dev@example.com/check",
            "https://someone@forge-reports.heinrich.dev/check",
            "https://heinrich.dev/check",
            "blob:https://forge-reports.heinrich.dev/0a1b",
            "file:///C:/Windows/System32/calc.exe",
            "/check/0a1b",
            "",
        ] {
            assert!(!own(other), "{other}");
        }
    }

    #[test]
    fn an_unknown_code_goes_by_its_status() {
        let refused = |status, code: &str| Trouble::Refused {
            status,
            code: code.to_owned(),
            retry_after: Some(5),
        };
        for status in [429, 503] {
            let retry_after = Some(5);
            let failure = BugReportFailure::Unavailable { retry_after };
            let outcome = refused(status, "tea_time").outcome();
            assert_eq!(outcome, BugReportOutcome::NotSent { failure });
        }
        let failure = BugReportFailure::ServerError;
        let outcome = refused(451, "tea_time").outcome();
        assert_eq!(outcome, BugReportOutcome::NotSent { failure });
    }

    #[test]
    fn only_what_may_pass_soon_is_tried_again() {
        let pauses = |status, code: &str, retry_after| {
            let trouble = Trouble::Refused {
                status,
                code: code.to_owned(),
                retry_after,
            };
            [1, 2, 3].map(|tries| trouble.pause(tries))
        };
        assert_eq!(pauses(502, "", None), [Some(1), None, None]);
        assert_eq!(pauses(503, "busy", Some(5)), [Some(5), Some(5), None]);
        assert_eq!(pauses(503, "tea_time", Some(3600)), [None; 3]);
        assert_eq!(pauses(503, "files_full", Some(5)), [None; 3]);
        assert_eq!(pauses(400, "tea_time", None), [None; 3]);
    }
}
