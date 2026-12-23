//! Watching one file, or those of a folder. The folder is watched, not the file, so a program
//! that saves through a temp file and a rename is seen too.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use notify_debouncer_mini::notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventKind, Debouncer, new_debouncer};
use sgf_core::paths::Case;

use super::DEBOUNCE;
use crate::state::relock;

/// The one file watched at a time, if any.
#[derive(Default)]
pub struct FileWatch(Mutex<Option<Watched>>);

struct Watched {
    path: PathBuf,
    _watch: FolderWatch,
}

impl FileWatch {
    /// Watch the file at `path` in place of whatever was watched; `None` stops watching.
    /// `touched` runs off the caller's thread once the file has settled, and after a watcher
    /// error, which may have hidden a change. A folder that cannot be watched is not reported.
    pub fn follow(&self, path: Option<&Path>, touched: impl Fn() + Send + 'static) {
        let mut slot = relock(&self.0);
        if slot.as_ref().map(|w| w.path.as_path()) == path {
            return;
        }
        let stopped = slot.take();
        *slot = path.and_then(|path| watch(path, touched));
        drop(slot);
        // Dropping a watcher hands its OS handles back, which blocks.
        if let Some(stopped) = stopped {
            tauri::async_runtime::spawn_blocking(move || drop(stopped));
        }
    }
}

fn watch(path: &Path, touched: impl Fn() + Send + 'static) -> Option<Watched> {
    let folder = path.parent().filter(|p| !p.as_os_str().is_empty())?;
    let name = path.file_name()?.to_owned();
    Some(Watched {
        path: path.to_path_buf(),
        _watch: watch_folder(folder, move |path| names_file(path, &name), touched)?,
    })
}

/// A live watch on the files of a folder; dropping it ends it.
pub type FolderWatch = Debouncer<RecommendedWatcher>;

/// Watch the files in `folder` that `watched` picks. `touched` runs as [`FileWatch::follow`]
/// says; `None` when the folder cannot be watched.
pub fn watch_folder(
    folder: &Path,
    watched: impl Fn(&Path) -> bool + Send + 'static,
    touched: impl Fn() + Send + 'static,
) -> Option<FolderWatch> {
    let mut debouncer = new_debouncer(DEBOUNCE, move |result: DebounceEventResult| {
        let settled = result.map_or(true, |events| {
            events
                .iter()
                .any(|e| e.kind == DebouncedEventKind::Any && watched(&e.path))
        });
        if settled {
            touched();
        }
    })
    .ok()?;
    debouncer
        .watcher()
        .watch(folder, RecursiveMode::NonRecursive)
        .ok()?;
    Some(debouncer)
}

/// Whether `path` names the watched file: by name alone, since only its folder is watched,
/// and case-blind where the file system is.
fn names_file(path: &Path, name: &OsStr) -> bool {
    path.file_name()
        .is_some_and(|own| Case::HERE.same_name(own, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_known_by_name_and_its_neighbours_are_not() {
        let name = OsStr::new("my_scenario.txt");
        assert!(names_file(Path::new("C:/mods/x/my_scenario.txt"), name));
        assert!(!names_file(
            Path::new("C:/mods/x/my_scenario.txt.bak-20261011-120000"),
            name
        ));
        assert!(!names_file(Path::new("C:/mods/x/.tmpA1b2C3"), name));
        assert!(!names_file(Path::new("C:/mods/x/my_scenario.txt~"), name));
        assert_eq!(
            names_file(Path::new("C:/mods/x/My_Scenario.TXT"), name),
            Case::HERE == Case::Blind
        );
    }
}
