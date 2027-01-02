//! A file watcher that tells of changes alone. Linux also reports every file that is opened,
//! which made the app take its own reading of the game's files for a change to them, reread
//! them, and so on until the breaker paused it.

use std::path::Path;
use std::time::Duration;

use notify_debouncer_mini::notify::event::{AccessKind, AccessMode};
use notify_debouncer_mini::notify::{
    Config, Event, EventHandler, EventKind, RecommendedWatcher, RecursiveMode, Result, Watcher,
    WatcherKind,
};
use notify_debouncer_mini::{Config as DebounceConfig, DebounceEventHandler, new_debouncer_opt};

/// A debounced [`ChangeWatcher`]; dropping it ends the watch.
pub type Debouncer = notify_debouncer_mini::Debouncer<ChangeWatcher>;

/// Tells `handler` of the paths that changed once each has sat still for `timeout`.
pub fn debouncer(timeout: Duration, handler: impl DebounceEventHandler) -> Result<Debouncer> {
    new_debouncer_opt(DebounceConfig::default().with_timeout(timeout), handler)
}

/// The OS watcher, without the events that leave a file as it was.
pub struct ChangeWatcher(RecommendedWatcher);

impl Watcher for ChangeWatcher {
    fn new<F: EventHandler>(mut handler: F, config: Config) -> Result<Self> {
        let changes = move |event: Result<Event>| {
            if event.as_ref().map_or(true, |e| is_change(e.kind)) {
                handler.handle_event(event);
            }
        };
        RecommendedWatcher::new(changes, config).map(Self)
    }

    fn watch(&mut self, path: &Path, mode: RecursiveMode) -> Result<()> {
        self.0.watch(path, mode)
    }

    fn unwatch(&mut self, path: &Path) -> Result<()> {
        self.0.unwatch(path)
    }

    fn configure(&mut self, config: Config) -> Result<bool> {
        self.0.configure(config)
    }

    fn kind() -> WatcherKind {
        RecommendedWatcher::kind()
    }
}

/// Whether an event of `kind` can mean new contents. Of the accesses only the close of a file
/// that was open for writing can.
fn is_change(kind: EventKind) -> bool {
    match kind {
        EventKind::Access(access) => access == AccessKind::Close(AccessMode::Write),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, channel};

    use notify_debouncer_mini::DebounceEventResult;

    use super::*;

    const STILL: Duration = Duration::from_millis(50);
    /// Long enough for a debounced event to come through on a busy machine.
    const PATIENCE: Duration = Duration::from_secs(10);
    /// How long nothing has to come for a read to count as unseen.
    const QUIET: Duration = Duration::from_millis(600);

    fn watching(folder: &Path) -> (Debouncer, Receiver<DebounceEventResult>) {
        let (tx, rx) = channel();
        let mut debouncer = debouncer(STILL, tx).expect("a watcher");
        debouncer
            .watcher()
            .watch(folder, RecursiveMode::Recursive)
            .expect("the folder is watched");
        (debouncer, rx)
    }

    #[test]
    fn reading_a_file_is_not_a_change() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("00_defines.txt");
        std::fs::write(&file, "a = 1").expect("the file");
        let (_debouncer, seen) = watching(dir.path());
        while seen.recv_timeout(QUIET).is_ok() {}

        std::fs::read_dir(dir.path()).expect("the folder").count();
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "a = 1");
        assert!(seen.recv_timeout(QUIET).is_err(), "a read was reported");
    }

    #[test]
    fn writing_a_file_is_a_change() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("00_defines.txt");
        std::fs::write(&file, "a = 1").expect("the file");
        let (_debouncer, seen) = watching(dir.path());

        std::fs::write(&file, "a = 2").expect("written again");
        let events = seen.recv_timeout(PATIENCE).expect("reported");
        assert!(
            events
                .expect("no error")
                .iter()
                .any(|e| e.path.ends_with("00_defines.txt"))
        );
    }
}
