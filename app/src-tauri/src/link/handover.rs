//! Passing a link to a copy of the app that already runs, through a folder the copies share.
//!
//! The launch leaves a request there and waits for a copy to take it. When its wait is over it
//! tries to take the request back the same way, so the link opens in exactly one copy, however
//! late another answers.

use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::Link;
use crate::shared_folder::SharedFolder;

/// How long a launch waits for a running copy before it opens the link itself.
pub const WAIT: Duration = Duration::from_secs(4);
const LOOK_EVERY: Duration = Duration::from_millis(50);
/// A file this old was left by a launch that was ended while it waited.
const STALE: Duration = Duration::from_secs(30);

/// What the name of a request for `link` starts with.
fn prefix(link: Link) -> &'static str {
    match link {
        Link::Other => "show-",
        Link::ReportABug => "report-",
    }
}

/// Have a running copy that uses `folder` open `link`. `false` when none runs, or none took the
/// link within `wait`: it is then this launch's to open, and no copy takes it any more.
pub fn hand_over(folder: &Path, link: Link, wait: Duration) -> bool {
    if !SharedFolder::in_use(folder) {
        return false;
    }
    let_others_come_to_front();
    // The system reuses process ids, and a mark an earlier launch left would hide the request.
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(0, |now| now.as_nanos());
    let id = std::process::id();
    let request = folder.join(format!("{}{id}-{now}", prefix(link)));
    if File::create_new(&request).is_err() {
        return false;
    }
    let ends = Instant::now() + wait;
    while request.exists() {
        let left = ends.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        std::thread::sleep(left.min(LOOK_EVERY));
    }
    !take(&request)
}

/// Take every request in `folder` that no one else has, and return the one that asks for most.
pub(super) fn take_left(folder: &Path) -> Option<Link> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    files
        .filter_map(|file| {
            let path = file.path();
            let link = asked_by(&path)?;
            (is_fresh(&path) && take(&path)).then_some(link)
        })
        .max()
}

pub(super) fn is_request(path: &Path) -> bool {
    asked_by(path).is_some()
}

/// The link the file at `path` asks to open, when it is a request.
fn asked_by(path: &Path) -> Option<Link> {
    let name = path.file_name()?.to_str()?;
    [Link::Other, Link::ReportABug]
        .into_iter()
        .find(|link| name.starts_with(prefix(*link)))
}

pub(super) fn is_fresh(file: &Path) -> bool {
    let left = std::fs::metadata(file).and_then(|meta| meta.modified());
    left.is_ok_and(|left| left.elapsed().is_ok_and(|age| age < STALE))
}

/// Take `request`, which only one caller ever does. Only one can make the mark beside it, and
/// whoever does takes the request away before the mark.
fn take(request: &Path) -> bool {
    let mark = mark_of(request);
    if File::create_new(&mark).is_err() {
        return false;
    }
    let there = request.exists();
    // A request that can't be deleted keeps its mark, so no one else takes it.
    if !there || std::fs::remove_file(request).is_ok() {
        let _ = std::fs::remove_file(mark);
    }
    there
}

fn mark_of(request: &Path) -> PathBuf {
    let mut name = OsString::from("taking-");
    name.push(request.file_name().unwrap_or_default());
    request.with_file_name(name)
}

/// Pass on the right to take the foreground, which Windows gives only to the process a click
/// started.
fn let_others_come_to_front() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
        // SAFETY: it takes no pointer, and a refusal only leaves the other window behind.
        unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    #[test]
    fn a_link_taken_as_the_wait_ends_opens_exactly_once() {
        let dir = tempfile::tempdir().unwrap();
        let running = SharedFolder::at(dir.path().to_owned(), |_| true);
        for round in 0..1000 {
            let over = AtomicBool::new(false);
            let copy = || {
                let mut taken = 0;
                while !over.load(Ordering::Relaxed) {
                    taken += usize::from(take_left(running.path()).is_some());
                }
                taken
            };
            let (handed_over, taken) = std::thread::scope(|scope| {
                let copies = [scope.spawn(copy), scope.spawn(copy)];
                // Half of them withdraw while the copies look.
                let wait = Duration::from_millis(round % 2);
                let handed_over = hand_over(dir.path(), Link::ReportABug, wait);
                over.store(true, Ordering::Relaxed);
                let taken: usize = copies.into_iter().map(|copy| copy.join().unwrap()).sum();
                (handed_over, taken)
            });
            assert_eq!(usize::from(handed_over), taken, "round {round}");
        }
    }

    fn soon<T>(look: impl Fn() -> Option<T>) -> T {
        let ends = Instant::now() + Duration::from_secs(10);
        while Instant::now() < ends {
            if let Some(found) = look() {
                return found;
            }
        }
        panic!("nothing came");
    }

    #[test]
    fn a_mark_left_by_an_earlier_launch_does_not_swallow_the_next_link() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path();
        let _running = SharedFolder::at(folder.to_owned(), |_| true);
        let launch = || {
            let folder = folder.to_owned();
            std::thread::spawn(move || hand_over(&folder, Link::Other, Duration::from_secs(1)))
        };
        let earlier = launch();
        let request = soon(|| {
            let files = std::fs::read_dir(folder).unwrap().flatten();
            files.map(|file| file.path()).find(|path| is_request(path))
        });
        assert!(!earlier.join().unwrap());
        File::create(mark_of(&request)).unwrap();

        let next = launch();
        assert_eq!(soon(|| take_left(folder)), Link::Other);
        assert!(next.join().unwrap());
    }

    #[test]
    fn a_request_of_a_launch_that_was_ended_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("report-abc");
        let request = File::create(&path).unwrap();
        request.set_modified(SystemTime::now() - 2 * STALE).unwrap();
        assert_eq!(take_left(dir.path()), None);
        request.set_modified(SystemTime::now()).unwrap();
        assert_eq!(take_left(dir.path()), Some(Link::ReportABug));
    }
}
