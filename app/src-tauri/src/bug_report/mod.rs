//! Sending a bug report to the report server, `server/reports` in the repository, whose routes
//! are the contract. Released copies keep the address and the contract for good.
//!
//! [`send`] is the one path a report takes: a ticket, the robot check when the server asks for
//! it, the text, each file, and word that this was all. Once the server has the text, the report
//! counts, whatever becomes of its files.

mod files;
pub(crate) mod report;
mod server;

use std::fmt::Write as _;
use std::path::PathBuf;
use std::pin::pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use futures_util::future::{Either, select};
use serde_json::json;
use sgf_core::views::SgfError;
use tauri::{AppHandle, Emitter, Manager, Runtime, Url};
use tokio::sync::watch;
use tokio::time::{sleep, timeout};

use crate::commands::blocking;
use crate::events::BUG_REPORT_EVENT;
use crate::log::{self, Log};
use crate::shared_folder::SharedFolder;
use crate::state::relock;
use crate::views::{
    BugPlace, BugReportFailure, BugReportFile, BugReportFileKind, BugReportForm, BugReportOutcome,
    BugReportPhase, MissingFile, MissingReason,
};
use files::{Attachment, Found};
use server::{Leave, Server, Text, Ticket, Trouble, own_page, segment};

const URL: &str = "https://forge-reports.heinrich.dev";
/// In a debug build, the address of another report server.
const OTHER_URL: &str = "SGF_REPORTS_URL";

/// How long to wait for the open document, which a command that hangs never lets go.
pub(crate) const DOCUMENT_WAIT: Duration = Duration::from_secs(2);
/// How often the server is asked whether the robot check is done, in seconds.
const CHECK_EVERY: u32 = 2;
/// How long an upload may go without a byte sent, or without an answer after the last one.
const IDLE: Duration = Duration::from_secs(90);
/// How long a cancelled report whose text is on its way may still arrive.
const CANCEL_GRACE: Duration = Duration::from_secs(3);
/// How long to wait for the answer that ends a report. The report counts without it.
const DONE_WAIT: Duration = Duration::from_secs(10);
/// How often the app is told of the progress.
const TELL_EVERY: Duration = Duration::from_millis(100);

/// The most characters the server takes.
const MAX_ANSWER: usize = 5_000;
const MAX_CONTACT: usize = 200;
const MAX_REPORT: usize = 20_000;
const MAX_TAG: usize = 40;

/// Where reports go, and what opens a page in the player's browser. It returns whether it did.
pub struct Origin {
    pub base: Url,
    pub browse: Box<dyn Fn(&str) -> bool + Send + Sync>,
    /// How long a second of the waits between two requests lasts, which a test cuts short.
    pub second: Duration,
}

impl Origin {
    pub fn of_build() -> Self {
        Self {
            base: base_url(cfg!(debug_assertions), std::env::var(OTHER_URL).ok()),
            browse: Box::new(|url| tauri_plugin_opener::open_url(url, None::<&str>).is_ok()),
            second: Duration::from_secs(1),
        }
    }
}

/// `other` in a debug build that has one, else the server every release sends to.
fn base_url(debug: bool, other: Option<String>) -> Url {
    other
        .filter(|_| debug)
        .and_then(|url| Url::parse(&url).ok())
        .unwrap_or_else(|| Url::parse(URL).expect("the server's address is a URL"))
}

#[derive(Default)]
pub struct BugReportState {
    /// Unset, nothing is ever sent.
    origin: OnceLock<Origin>,
    /// Where the copies on their way are. An app that ends while it sends leaves its copies
    /// behind, for the next start to delete. Unset, no file is ever sent.
    folder: OnceLock<SharedFolder>,
    /// Held while a report is on its way. Dropping it cancels.
    going_on: Mutex<Option<watch::Sender<()>>>,
    unanswered: Mutex<Option<Unanswered>>,
}

/// A report the server may have, though its answer never came. Asked again with its ticket, the
/// server doesn't store it twice.
struct Unanswered {
    ticket: Ticket,
    typed: Typed,
}

/// What the player wrote and picked, which makes it the same report or another one.
#[derive(Clone, PartialEq)]
struct Typed {
    what: String,
    before: String,
    place: BugPlace,
    contact: String,
}

impl BugReportState {
    /// Send reports to `origin`, set once.
    pub fn send_to(&self, origin: Origin) {
        let _ = self.origin.set(origin);
    }

    /// Keep the copies of files on their way in `folder`, set once, and delete what an earlier
    /// run left there.
    pub fn copy_to(&self, folder: PathBuf) {
        self.folder
            .get_or_init(|| SharedFolder::at(folder, |_| true));
    }

    /// The ticket of the last report, if its answer never came and it was the same report.
    fn take_unanswered(&self, typed: &Typed) -> Option<Ticket> {
        let last = relock(&self.unanswered).take()?;
        (last.typed == *typed && last.ticket.is_fresh()).then_some(last.ticket)
    }

    /// Stop the report on its way, if there is one.
    pub fn cancel(&self) {
        *relock(&self.going_on) = None;
    }

    /// A new report is on its way, in place of any other.
    fn begin(&self) -> watch::Receiver<()> {
        let (going_on, cancelled) = watch::channel(());
        *relock(&self.going_on) = Some(going_on);
        cancelled
    }
}

/// The files the player can send, in the order they are sent. `game_log` is where Stellaris's
/// `error.log` would be.
pub fn list_files<R: Runtime>(app: &AppHandle<R>, game_log: Option<PathBuf>) -> Vec<BugReportFile> {
    files::find(app, game_log)
        .iter()
        .filter_map(Found::view)
        .collect()
}

/// Copy the files `form` names. The ones that can't be are missing.
fn collect_files<R: Runtime>(
    app: &AppHandle<R>,
    form: &BugReportForm,
    game_log: Option<PathBuf>,
) -> Collected {
    let (log, state) = (app.state::<Log>(), app.state::<BugReportState>());
    let folder = state.folder.get();
    let wanted = |kind| {
        form.files.contains(&kind)
            && (kind != BugReportFileKind::GameLog || form.place == BugPlace::Game)
    };
    let copies: Vec<Attachment> = files::find(app, game_log)
        .iter()
        .filter(|found| wanted(found.kind))
        .filter_map(|found| found.copy(folder?, &log).ok())
        .collect();
    let missing = form.files.iter().copied().filter(|&kind| {
        let copied = copies.iter().any(|copy| copy.kind == kind);
        wanted(kind) && !copied
    });
    Collected {
        missing: missing
            .map(|kind| lacks(kind, MissingReason::Failed))
            .collect(),
        copies,
    }
}

struct Collected {
    copies: Vec<Attachment>,
    missing: Vec<MissingFile>,
}

fn lacks(kind: BugReportFileKind, reason: MissingReason) -> MissingFile {
    MissingFile { kind, reason }
}

/// Send the report in `form` with its files, emitting `sgf://bug-report` as it goes. `game_log`
/// finds where Stellaris's `error.log` would be. The log gets the report's number, and nothing of
/// what the player wrote.
pub async fn send<R: Runtime>(
    app: &AppHandle<R>,
    form: BugReportForm,
    game_log: impl FnOnce(&AppHandle<R>) -> Option<PathBuf> + Send + 'static,
) -> Result<BugReportOutcome, SgfError> {
    let state = app.state::<BugReportState>();
    let cancel = state.begin();
    let reader = app.clone();
    let (form, collected) = blocking(move || {
        let game_log = game_log(&reader);
        let collected = collect_files(&reader, &form, game_log);
        (form, collected)
    })
    .await?;
    let server = state
        .origin
        .get()
        .and_then(|origin| Some((origin, Server::at(&origin.base).ok()?)));
    let Some((origin, server)) = server else {
        return Ok(BugReportOutcome::NotSent {
            failure: BugReportFailure::NoConnection,
        });
    };
    let emitter = app.clone();
    let app_version = tag(&app.package_info().version.to_string());
    let typed = Typed {
        what: form.what.clone(),
        before: form.before.clone(),
        place: form.place,
        contact: form.contact.clone(),
    };
    let sending = Sending {
        server,
        origin,
        state: &state,
        typed,
        text: text_of(&form, &app_version),
        app_version,
        cancel,
        progress: Arc::new(Progress::new(move |phase| {
            let _ = emitter.emit(BUG_REPORT_EVENT, phase);
        })),
    };
    let (outcome, said) = sending.run(collected).await;
    log::note(app, &format!("Bug report {said}"));
    Ok(outcome)
}

/// The body of the report. What the server would refuse for its length is cut.
fn text_of(form: &BugReportForm, app_version: &str) -> String {
    let cut = |text: &str, max| text.chars().take(max).collect::<String>();
    let optional = |text: &str, max| Some(cut(text.trim(), max)).filter(|text| !text.is_empty());
    json!({
        "what": cut(&form.what, MAX_ANSWER),
        "before": optional(&form.before, MAX_ANSWER),
        "place": form.place,
        "contact": optional(&form.contact, MAX_CONTACT),
        "report": cut(&form.report, MAX_REPORT),
        "language": tag(&form.language),
        "app_version": app_version,
    })
    .to_string()
}

/// `text` in the characters the server takes in a version or a language.
fn tag(text: &str) -> String {
    let kept = |c: &char| c.is_ascii_alphanumeric() || "-_.+".contains(*c);
    let tag: String = text.chars().filter(kept).take(MAX_TAG).collect();
    match tag.is_empty() {
        true => "unknown".to_owned(),
        false => tag,
    }
}

/// A report on its way.
struct Sending<'a> {
    server: Server,
    origin: &'a Origin,
    state: &'a BugReportState,
    typed: Typed,
    text: String,
    app_version: String,
    cancel: watch::Receiver<()>,
    progress: Arc<Progress>,
}

/// The server has the text.
struct Accepted {
    ticket: Ticket,
    number: String,
}

impl Sending<'_> {
    /// Send it all; how it ended, for the player and for the log.
    async fn run(&self, collected: Collected) -> (BugReportOutcome, String) {
        self.progress.tell(BugReportPhase::Connecting);
        let Accepted { ticket, number } = match self.send_text(&collected.copies).await {
            Ok(accepted) => accepted,
            Err(trouble) => return (trouble.outcome(), format!("not sent: {trouble}")),
        };
        let mut said = format!("{number} sent");
        let mut missing = collected.missing;
        for file in &missing {
            let _ = write!(said, ", {} not read", segment(file.kind));
        }
        missing.extend(self.send_files(&ticket, &collected.copies, &mut said).await);
        // Without this the server waits for the ticket to expire.
        let _ = timeout(DONE_WAIT, self.server.done(&ticket)).await;
        (BugReportOutcome::Sent { number, missing }, said)
    }

    /// Get the text to the server.
    async fn send_text(&self, files: &[Attachment]) -> Result<Accepted, Trouble> {
        let first = match self.state.take_unanswered(&self.typed) {
            Some(ticket) => self.post_text(files, ticket).await,
            None => self.start_anew(files).await,
        };
        match first {
            Err(trouble) if trouble.is_lost_ticket() => self.start_anew(files).await,
            tried => tried,
        }
    }

    async fn start_anew(&self, files: &[Attachment]) -> Result<Accepted, Trouble> {
        let ticket = self.insist(|| self.server.ticket(&self.app_version));
        let ticket = self.unless_cancelled(ticket).await?;
        self.unless_cancelled(self.pass_check(&ticket)).await?;
        self.post_text(files, ticket).await
    }

    async fn post_text(&self, files: &[Attachment], ticket: Ticket) -> Result<Accepted, Trouble> {
        let size: u64 = taken(files, ticket.room).map(|file| file.size).sum();
        self.progress.begin(self.text.len() as u64 + size);
        match self.insist(|| self.post_text_once(&ticket)).await {
            Ok(number) => {
                self.progress.reach(self.text.len() as u64);
                Ok(Accepted { ticket, number })
            }
            Err(trouble) => {
                if !trouble.is_lost_ticket() {
                    let typed = self.typed.clone();
                    *relock(&self.state.unanswered) = Some(Unanswered { ticket, typed });
                }
                Err(trouble)
            }
        }
    }

    /// Once the text is out, cancelling may be too late, so its answer still gets a moment.
    async fn post_text_once(&self, ticket: &Ticket) -> Result<String, Trouble> {
        let leave = Leave::default();
        let text = Text::new(&self.text, leave.clone());
        let answer = pin!(self.server.report(ticket, text));
        match select(pin!(self.cancelled()), answer).await {
            Either::Right((answer, _)) => answer,
            Either::Left(_) if leave.take() => Err(Trouble::Cancelled),
            Either::Left(((), answer)) => match timeout(CANCEL_GRACE, answer).await {
                Ok(Ok(number)) => Ok(number),
                _ => Err(Trouble::Cancelled),
            },
        }
    }

    /// Have the player do the robot check in the browser, when the server asks for it.
    async fn pass_check(&self, ticket: &Ticket) -> Result<(), Trouble> {
        let Some(url) = &ticket.check_url else {
            return Ok(());
        };
        let page = own_page(&self.origin.base, url).ok_or(Trouble::StrangeCheck)?;
        self.progress.tell(BugReportPhase::WaitingForCheck);
        if !(self.origin.browse)(page.as_str()) {
            return Err(Trouble::NoBrowser);
        }
        while ticket.is_fresh() {
            sleep(self.origin.second * CHECK_EVERY).await;
            match self.server.is_ready(ticket).await {
                Ok(true) => return Ok(()),
                Err(trouble) if trouble.is_lost_ticket() && ticket.is_fresh() => {
                    return Err(trouble);
                }
                // Out of reach for now, or not done.
                Ok(false) | Err(_) => {}
            }
        }
        Err(Trouble::CheckNotFinished)
    }

    /// Send each of `files` that the server has room for; the ones it doesn't have, with a word
    /// on each in `said`.
    async fn send_files(
        &self,
        ticket: &Ticket,
        files: &[Attachment],
        said: &mut String,
    ) -> Vec<MissingFile> {
        let mut missing = Vec::new();
        let mut lost = |kind, reason, why: &dyn std::fmt::Display| {
            let _ = write!(said, ", {} not sent: {why}", segment(kind));
            missing.push(lacks(kind, reason));
        };
        for file in files {
            if !taken(files, ticket.room).any(|taken| taken.kind == file.kind) {
                let reason = match ticket.room {
                    0 => MissingReason::ServerFull,
                    _ => MissingReason::TooLarge,
                };
                lost(file.kind, reason, &"no room on the server");
            }
        }
        let mut before = self.text.len() as u64;
        // Set once nothing more can get through.
        let mut over = None;
        for file in taken(files, ticket.room) {
            if over.is_none() {
                let sent = self.insist(|| self.try_file(ticket, file, before));
                match self.unless_cancelled(sent).await {
                    Ok(()) => {}
                    Err(trouble) if trouble.is_lost_ticket() || trouble == Trouble::Cancelled => {
                        over = Some(trouble);
                    }
                    Err(trouble) => lost(file.kind, trouble.missing(), &trouble),
                }
            }
            if let Some(trouble) = &over {
                lost(file.kind, trouble.missing(), trouble);
            }
            before += file.size;
            self.progress.reach(before);
        }
        missing
    }

    /// Send `file` once. `before` is how many bytes went before it.
    async fn try_file(
        &self,
        ticket: &Ticket,
        file: &Attachment,
        before: u64,
    ) -> Result<(), Trouble> {
        self.progress.reach(before);
        let progress = Arc::clone(&self.progress);
        let body = file
            .body(move |read| progress.reach(before + read))
            .map_err(|_| Trouble::NoFile)?;
        let mut upload = pin!(self.server.file(ticket, file.kind, body));
        loop {
            let sent = self.progress.sent();
            match timeout(IDLE, &mut upload).await {
                Ok(answered) => return answered,
                Err(_) if self.progress.sent() == sent => return Err(Trouble::NoAnswer),
                Err(_) => {}
            }
        }
    }

    /// Do `ask`, again where the trouble may only have been bad luck or a busy server.
    async fn insist<T, F: Future<Output = Result<T, Trouble>>>(
        &self,
        ask: impl Fn() -> F,
    ) -> Result<T, Trouble> {
        let mut tries = 1;
        loop {
            let trouble = match ask().await {
                Ok(done) => return Ok(done),
                Err(trouble) => trouble,
            };
            let Some(pause) = trouble.pause(tries) else {
                return Err(trouble);
            };
            self.unless_cancelled(async {
                sleep(self.origin.second * pause).await;
                Ok(())
            })
            .await?;
            tries += 1;
        }
    }

    /// What `work` comes to, or [`Trouble::Cancelled`] as soon as the player cancels.
    async fn unless_cancelled<T>(
        &self,
        work: impl Future<Output = Result<T, Trouble>>,
    ) -> Result<T, Trouble> {
        match select(pin!(self.cancelled()), pin!(work)).await {
            Either::Left(_) => Err(Trouble::Cancelled),
            Either::Right((done, _)) => done,
        }
    }

    async fn cancelled(&self) {
        let mut cancel = self.cancel.clone();
        while cancel.changed().await.is_ok() {}
    }
}

/// The ones of `files` that go where there is `room`: over it, the backup stays first and then
/// the document. The logs always go, unless the server takes no files at all.
fn taken(files: &[Attachment], room: u64) -> impl Iterator<Item = &Attachment> {
    use BugReportFileKind::{Backup, Document};
    let size = |without: &[BugReportFileKind]| -> u64 {
        let sent = files.iter().filter(|file| !without.contains(&file.kind));
        sent.map(|file| file.size).sum()
    };
    let steps: [&'static [BugReportFileKind]; 3] = [&[], &[Backup], &[Backup, Document]];
    let without = steps
        .into_iter()
        .find(|without| size(without) <= room)
        .unwrap_or(steps[2]);
    files
        .iter()
        .filter(move |file| room > 0 && !without.contains(&file.kind))
}

/// Tells the app how far the report has got.
struct Progress {
    tell: Box<dyn Fn(BugReportPhase) + Send + Sync>,
    total: AtomicU64,
    sent: AtomicU64,
    told: Mutex<Option<Instant>>,
}

impl Progress {
    fn new(tell: impl Fn(BugReportPhase) + Send + Sync + 'static) -> Self {
        Self {
            tell: Box::new(tell),
            total: AtomicU64::new(0),
            sent: AtomicU64::new(0),
            told: Mutex::default(),
        }
    }

    fn tell(&self, phase: BugReportPhase) {
        (self.tell)(phase);
    }

    /// Start on `total` bytes.
    fn begin(&self, total: u64) {
        self.total.store(total, Ordering::Relaxed);
        *relock(&self.told) = None;
        self.reach(0);
    }

    fn reach(&self, sent: u64) {
        let total = self.total.load(Ordering::Relaxed);
        self.sent.store(sent, Ordering::Relaxed);
        let mut told = relock(&self.told);
        if sent < total && told.is_some_and(|told| told.elapsed() < TELL_EVERY) {
            return;
        }
        *told = Some(Instant::now());
        self.tell(BugReportPhase::Sending { sent, total });
    }

    fn sent(&self) -> u64 {
        self.sent.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_debug_build_takes_another_address() {
        let other = || Some("http://127.0.0.1:8080".to_owned());
        assert_eq!(base_url(true, other()).as_str(), "http://127.0.0.1:8080/");
        for base in [
            base_url(false, other()),
            base_url(true, None),
            base_url(true, Some("nonsense".to_owned())),
        ] {
            assert_eq!(base.as_str(), "https://forge-reports.heinrich.dev/");
        }
    }

    #[test]
    fn a_tag_has_only_what_the_server_takes() {
        assert_eq!(tag("0.31.2-rc.1+a"), "0.31.2-rc.1+a");
        assert_eq!(tag("pt BR/\u{e9}"), "ptBR");
        assert_eq!(tag(&"a".repeat(50)).len(), 40);
        assert_eq!(tag("\u{e9}"), "unknown");
    }
}
