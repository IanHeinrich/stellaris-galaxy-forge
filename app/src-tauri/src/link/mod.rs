//! The link `galaxyforge://report-a-bug`, which shows the bug report form. Any web page can open
//! it, so a link never does more than bring the app up and show the form.
//!
//! Windows and Linux start the app with the link as an argument, and [`hand_over`] passes it to a
//! copy that already runs. macOS tells the running app of it by an event.

mod handover;

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::commands::LINK_EVENT;
use crate::shared_folder::SharedFolder;
use crate::state::relock;
use crate::watch::file::{FolderWatch, watch_folder};
pub use handover::{WAIT, hand_over};

/// The scheme the installers register, from `tauri.conf.json`.
pub const SCHEME: &str = "galaxyforge";

/// What a link asks for, the most last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Link {
    /// Any other link of the scheme, which only brings the app up.
    Other,
    ReportABug,
}

impl Link {
    /// The link `text` is; `None` for anything outside the scheme.
    pub fn parse(text: &str) -> Option<Self> {
        let (scheme, rest) = text.split_once(':')?;
        if !scheme.eq_ignore_ascii_case(SCHEME) {
            return None;
        }
        // A browser or the system may add the slash.
        let rest = rest.strip_suffix('/').unwrap_or(rest);
        Some(match rest.eq_ignore_ascii_case("//report-a-bug") {
            true => Self::ReportABug,
            false => Self::Other,
        })
    }

    /// Take the link out of `args`, leaving every other argument.
    pub fn take_from(args: &mut Vec<OsString>) -> Option<Self> {
        let mut link = None;
        args.retain(|arg| {
            let found = Self::parse(&arg.to_string_lossy());
            link = link.max(found);
            found.is_none()
        });
        link
    }
}

#[derive(Default)]
pub struct LinkState {
    /// Opened in this copy, and not yet taken by the web view.
    waiting: Mutex<Option<Link>>,
    /// Where later launches leave their links. Unset, none is taken over.
    left: OnceLock<Left>,
}

struct Left {
    folder: SharedFolder,
    _watch: Mutex<Option<FolderWatch>>,
}

/// Open `link` in this copy, once the web view asks for it.
pub fn open<R: Runtime>(app: &AppHandle<R>, link: Link) {
    let state = app.state::<LinkState>();
    let mut waiting = relock(&state.waiting);
    *waiting = (*waiting).max(Some(link));
    drop(waiting);
    let _ = app.emit(LINK_EVENT, ());
}

/// Take over the links that later launches leave in `folder`, set once. Without a watch on it
/// they open themselves.
pub fn take_over_from<R: Runtime>(app: &AppHandle<R>, folder: PathBuf) {
    app.state::<LinkState>().left.get_or_init(|| {
        let teller = app.clone();
        // A launch may be waiting that left its link for a copy that has just closed.
        let folder = SharedFolder::at(folder, |file| !handover::is_fresh(file));
        let watch = watch_folder(folder.path(), handover::is_request, move || {
            let _ = teller.emit(LINK_EVENT, ());
        });
        Left {
            folder,
            _watch: Mutex::new(watch),
        }
    });
}

/// The link opened since the last call, in this copy or by a later launch, with the window
/// brought to the front for it. Only the web view calls this, so a copy that hangs takes none.
pub fn take<R: Runtime>(app: &AppHandle<R>) -> Option<Link> {
    let state = app.state::<LinkState>();
    let own = relock(&state.waiting).take();
    let left = state.left.get();
    let link = own.max(left.and_then(|left| handover::take_left(left.folder.path())))?;
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
    Some(link)
}
