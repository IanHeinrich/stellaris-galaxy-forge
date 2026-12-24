//! The log a player can send with a bug report: one text file per run in the app's log
//! folder, which leaves the PC only when the player sends it. It starts once `run` names the
//! folder; until then nothing is kept.
//!
//! The writer's lock is always the last one taken, so any code may write a line. A failure to
//! write is dropped, because a command must not fail over its log.

mod files;
mod redact;

use std::backtrace::Backtrace;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use sgf_core::ops::switches::Level;
use sgf_gamedata::GameData;
use sgf_gamedata::install::mods::ModStatus;
use sysinfo::System;
use tauri::{AppHandle, Emitter, Manager, Runtime};

pub use files::KEPT_FILES;
use redact::Redactor;

use crate::commands::CRASHED_EVENT;
use crate::state::{relock, relock_within};

/// The size a file stops growing at, but for a panic.
pub const MAX_FILE: usize = 1_000_000;
/// The longest entry, in characters.
const MAX_ENTRY: usize = 16_000;
/// How many entries a report quotes: the last crash and the newest others.
const QUOTED: usize = 40;
const FULL: &str = "The log is full, so only a crash is still written.";
/// What the entry of a panic starts with.
const CRASH: &str = "Crash: ";
/// How long a panic waits for another thread to finish writing its line.
const PANIC_WAIT: Duration = Duration::from_millis(500);
/// The thread that tells the app of a panic, whose own panic is not told of.
const TELLER: &str = "crash-event";

/// The log of this run. A clone is a handle on the same one.
#[derive(Clone, Default)]
pub struct Log(Arc<OnceLock<Running>>);

struct Running {
    folder: PathBuf,
    /// `None` when it could not be made.
    path: Option<PathBuf>,
    redactor: Redactor,
    writer: Mutex<Writer>,
    /// The log of an earlier run that crashed, and whether the app has yet to ask of it.
    crashed: Option<PathBuf>,
    unasked: AtomicBool,
    /// The mark that this run crashed, locked while it lives.
    mark: Mutex<Option<File>>,
}

#[derive(Default)]
struct Writer {
    file: Option<File>,
    written: usize,
    full: bool,
    last: String,
    recent: VecDeque<String>,
}

impl Log {
    /// Start a file in `folder`, writing `home` as `~` in every entry.
    fn keep_in(&self, folder: PathBuf, home: Option<&Path>) {
        self.0.get_or_init(|| {
            let crashed = files::take_crashed(&folder);
            let (path, file) = files::create(&folder).unzip();
            files::prune(&folder);
            Running {
                path,
                redactor: Redactor::new(home),
                writer: Mutex::new(Writer {
                    file,
                    ..Writer::default()
                }),
                unasked: AtomicBool::new(crashed.is_some()),
                crashed,
                mark: Mutex::default(),
                folder,
            }
        });
    }

    /// Write `text` as one entry.
    pub fn note(&self, text: &str) {
        self.note_cut(text, MAX_ENTRY);
    }

    /// Write the first `max` characters of `text` as one entry.
    pub fn note_cut(&self, text: &str, max: usize) {
        if let Some(running) = self.0.get() {
            running.write(text, max, false);
        }
    }

    /// The folder of the logs; `None` until it is named.
    pub fn folder(&self) -> Option<&Path> {
        self.0.get().map(|running| running.folder.as_path())
    }

    /// The file of this run, then the newest of the other runs'.
    pub fn newest_files(&self) -> (Option<PathBuf>, Option<PathBuf>) {
        let Some(running) = self.0.get() else {
            return (None, None);
        };
        let other = files::newest_but(&running.folder, running.path.as_deref());
        (running.path.clone(), other)
    }

    /// Whether the last run crashed: true once.
    pub fn take_crashed(&self) -> bool {
        let running = self.0.get();
        running.is_some_and(|running| running.unasked.swap(false, Ordering::Relaxed))
    }

    /// The run ends as it should, so the next one has no crash to tell of. Returns whether this
    /// run had crashed, for [`Log::reopen`].
    pub fn close(&self) -> bool {
        let Some(running) = self.0.get() else {
            return false;
        };
        running.write("Closed", MAX_ENTRY, false);
        let Some(mark) = relock(&running.mark).take() else {
            return false;
        };
        drop(mark);
        if let Some(path) = &running.path {
            let _ = std::fs::remove_file(files::mark_of(path));
        }
        true
    }

    /// The run goes on after [`Log::close`], for the reason `why`. `crashed` is what that
    /// returned.
    pub fn reopen(&self, crashed: bool, why: &str) {
        let Some(running) = self.0.get() else {
            return;
        };
        running.write(&format!("Not closed: {why}"), MAX_ENTRY, false);
        if crashed {
            running.mark_crashed();
        }
    }

    /// `text` as an entry would hold it, cut to `max` characters.
    pub fn clean(&self, text: &str, max: usize) -> String {
        match self.0.get() {
            Some(running) => running.redactor.clean(text, max),
            None => Redactor::default().clean(text, max),
        }
    }

    /// `text`, however many lines, without the player's name in a path.
    pub fn redact(&self, text: &str) -> String {
        match self.0.get() {
            Some(running) => running.redactor.redact(text),
            None => Redactor::default().redact(text),
        }
    }

    /// The [`QUOTED`] entries of this run to quote, oldest first.
    pub fn recent(&self) -> Vec<String> {
        self.0.get().map_or_else(Vec::new, |running| {
            relock(&running.writer).recent.iter().cloned().collect()
        })
    }

    /// The [`QUOTED`] entries of the last run to quote, when it crashed.
    pub fn crashed_run(&self) -> Vec<String> {
        let path = self.0.get().and_then(|running| running.crashed.as_deref());
        path.map_or_else(Vec::new, |path| files::last_entries(path).into())
    }

    fn panicked(&self, info: &PanicHookInfo<'_>) {
        let Some(running) = self.0.get() else {
            return;
        };
        let message = info.payload_as_str().unwrap_or("no message");
        let place = info
            .location()
            .map_or_else(|| "an unknown place".to_owned(), ToString::to_string);
        let trace = Backtrace::force_capture().to_string();
        running.write(
            &format!("{CRASH}{message}\nat {place}\n{}", own_frames(&trace)),
            MAX_ENTRY,
            true,
        );
        running.mark_crashed();
    }
}

impl Running {
    /// The one place an entry is written. A panic is written past the cap, and also when this
    /// thread holds the writer, since it may have panicked there.
    fn write(&self, text: &str, max: usize, panic: bool) {
        let text = self.redactor.clean(text, max);
        let entry = format!("{} {text}\n", files::Utc::of(SystemTime::now()));
        let writer = match panic {
            false => Some(relock(&self.writer)),
            true => relock_within(&self.writer, PANIC_WAIT),
        };
        if let Some(mut writer) = writer {
            writer.write(text, &entry, panic);
        } else if let Some(path) = &self.path {
            let file = OpenOptions::new().append(true).open(path);
            let _ = file.and_then(|mut file| file.write_all(entry.as_bytes()));
        }
    }

    fn mark_crashed(&self) {
        let Some(path) = &self.path else {
            return;
        };
        if let Some(mut mark) = relock_within(&self.mark, PANIC_WAIT)
            && mark.is_none()
        {
            *mark = files::mark(path);
        }
    }
}

impl Writer {
    fn write(&mut self, text: String, entry: &str, panic: bool) {
        if text == self.last {
            return;
        }
        self.last = text;
        self.recent.push_back(entry.trim_end().to_owned());
        keep_quoted(&mut self.recent);
        if !panic {
            if self.full {
                return;
            }
            if self.written + entry.len() + 2 * FULL.len() > MAX_FILE {
                self.full = true;
                self.append(&format!("{} {FULL}\n", files::Utc::of(SystemTime::now())));
                return;
            }
        }
        self.append(entry);
    }

    fn append(&mut self, entry: &str) {
        if let Some(file) = &mut self.file {
            // One unbuffered write, so the entry is the system's by the time of a crash.
            let _ = file.write_all(entry.as_bytes());
            self.written += entry.len();
        }
    }
}

/// Whether `entry`, with its time, is a panic's.
pub(crate) fn is_crash(entry: &str) -> bool {
    entry
        .split_once(' ')
        .and_then(|(_, rest)| rest.split_once(' '))
        .is_some_and(|(_, text)| text.starts_with(CRASH))
}

/// Drop the oldest of `entries` past [`QUOTED`], but never the last crash.
fn keep_quoted(entries: &mut VecDeque<String>) {
    while entries.len() > QUOTED {
        let crash = entries.iter().rposition(|entry| is_crash(entry));
        entries.remove(usize::from(crash == Some(0)));
    }
}

/// The frames of `trace` between the panic's own machinery and the thread's start. Empty where the
/// build kept no names, as a release on Windows does: it has nothing but `<unknown>` to tell.
fn own_frames(trace: &str) -> String {
    let lines: Vec<&str> = trace.lines().collect();
    let is_place = |line: &&str| line.trim_start().starts_with("at ");
    let machinery = |line: &&str| line.contains("__rust_end_short_backtrace");
    let Some(last) = lines.iter().rposition(machinery) else {
        return String::new();
    };
    let start = last + 1 + lines[last + 1..].iter().take_while(|l| is_place(l)).count();
    let end = lines[start..]
        .iter()
        .position(|line| line.contains("__rust_begin_short_backtrace"))
        .map_or(lines.len(), |i| start + i);
    lines[start..end].join("\n")
}

/// Write `text` to the log of `app`.
pub fn note<R: Runtime>(app: &AppHandle<R>, text: &str) {
    app.state::<Log>().note(text);
}

/// Start the log in the app's own log folder.
pub fn start<R: Runtime>(app: &AppHandle<R>) {
    if let Ok(folder) = app.path().app_log_dir() {
        start_in(app, folder, app.path().home_dir().ok().as_deref());
    }
}

/// Start the log in `folder`, for a player whose home folder is `home`.
pub fn start_in<R: Runtime>(app: &AppHandle<R>, folder: PathBuf, home: Option<&Path>) {
    app.state::<Log>().keep_in(folder, home);
    note(app, &format!("Started: {}, {}", app_version(app), system()));
}

/// From now on, write every panic of this process to the log of `app` and tell the web view.
pub fn catch_panics<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    // Asking the app for it takes a lock the panicking thread may hold.
    let log = app.state::<Log>().inner().clone();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log.panicked(info);
        previous(info);
        if std::thread::current().name() == Some(TELLER) {
            return;
        }
        let app = app.clone();
        // On a thread of its own, because emitting takes locks this one may hold.
        let _ = std::thread::Builder::new()
            .name(TELLER.to_owned())
            .spawn(move || app.emit(CRASHED_EVENT, ()));
    }));
}

/// `Galaxy Forge 0.31.2 (release)`.
pub(crate) fn app_version<R: Runtime>(app: &AppHandle<R>) -> String {
    let build = match cfg!(debug_assertions) {
        true => "debug",
        false => "release",
    };
    format!("Galaxy Forge {} ({build})", app.package_info().version)
}

/// `Windows 11 Pro (26200)`.
pub(crate) fn system() -> String {
    let name = System::long_os_version().unwrap_or_else(|| std::env::consts::OS.to_owned());
    match System::kernel_version() {
        Some(kernel) => format!("{name} ({kernel})"),
        None => name,
    }
}

/// `Stellaris 4.6.2`, with what the install says of its version.
pub(crate) fn game_version(gd: &GameData) -> String {
    let version = gd.version.as_deref().unwrap_or("of an unknown version");
    format!("Stellaris {version}")
}

/// Each mod of the playset by name, with its Workshop id when it has one.
pub(crate) fn mods(gd: &GameData) -> Vec<String> {
    let shown = gd.mods.iter().map(|m| {
        let workshop = m.id.strip_prefix("ugc_");
        let missing = match m.status {
            ModStatus::Loaded => "",
            ModStatus::Missing => ", files missing",
        };
        match workshop {
            Some(id) => format!("{} ({id}{missing})", m.name),
            None => format!("{} (not from the Workshop{missing})", m.name),
        }
    });
    shown.collect()
}

/// `off: Moving a system; warned: Adding a planet`, or `nothing off or warned`.
pub(crate) fn in_force<'a>(problems: impl IntoIterator<Item = (Level, &'a str)>) -> String {
    let (mut off, mut warned) = (Vec::new(), Vec::new());
    for (level, title) in problems {
        match level {
            Level::Off => off.push(title),
            Level::Warn => warned.push(title),
        }
    }
    let said: Vec<String> = [("off", off), ("warned", warned)]
        .into_iter()
        .filter(|(_, titles)| !titles.is_empty())
        .map(|(level, titles)| format!("{level}: {}", titles.join(", ")))
        .collect();
    match said.is_empty() {
        true => "nothing off or warned".to_owned(),
        false => said.join("; "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panic_while_its_thread_holds_the_writer_is_still_written() {
        let dir = tempfile::tempdir().unwrap();
        let log = Log::default();
        log.keep_in(dir.path().to_owned(), None);
        let running = log.0.get().expect("started");
        let held = relock(&running.writer);
        running.write("Crash: inside the log", MAX_ENTRY, true);
        drop(held);
        let text = std::fs::read_to_string(running.path.as_ref().expect("a file")).unwrap();
        assert!(text.contains("Crash: inside the log"), "{text}");
    }

    #[test]
    fn a_panic_is_written_past_the_cap() {
        let dir = tempfile::tempdir().unwrap();
        let log = Log::default();
        log.keep_in(dir.path().to_owned(), None);
        let running = log.0.get().expect("started");
        for i in 0..100 {
            log.note(&format!("{i} {}", "x".repeat(15_000)));
        }
        running.write("Crash: past the cap", MAX_ENTRY, true);
        log.note("not written");
        let text = std::fs::read_to_string(running.path.as_ref().expect("a file")).unwrap();
        assert!(text.trim_end().ends_with("Crash: past the cap"));
    }

    #[test]
    fn a_trace_keeps_the_frames_between_the_machinery() {
        let trace = "   0: std::backtrace::Backtrace::create\n             at /rustc/backtrace.rs:331\n   1: std::sys::backtrace::__rust_end_short_backtrace<x>\n             at /rustc/sys.rs:1\n   2: sgf_core::apply\n             at src/apply.rs:9\n   3: std::sys::backtrace::__rust_begin_short_backtrace<y>\n";
        assert_eq!(
            own_frames(trace),
            "   2: sgf_core::apply\n             at src/apply.rs:9"
        );
        assert_eq!(own_frames("   0: <unknown>"), "");
    }
}
