//! The files that can go with a bug report: where each one is, and the copy of it that is sent.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::Bytes;
use http_body::{Frame, SizeHint};
use tauri::{AppHandle, Manager, Runtime};
use tempfile::NamedTempFile;
use tokio::sync::mpsc;

use super::DOCUMENT_WAIT;
use crate::log::Log;
use crate::state::held_within;
use crate::views::{BugReportFile, BugReportFileKind as Kind};

/// The most of a log that is sent: its end. The server takes a little more.
const MAX_LOG: u64 = 2_000_000;
/// How much of a file is read at a time, and how many such pieces wait to be sent.
const PIECE: usize = 64 * 1024;
const WAITING: usize = 2;

/// Where the copies on their way are. An app that ends while it sends leaves its copies behind,
/// for the next start to delete.
pub struct Folder {
    path: PathBuf,
    /// Each running app holds a share of the lock, so that none deletes the copies of another.
    _lock: Option<File>,
}

impl Folder {
    const LOCK: &str = "lock";

    /// Use `path`, a folder for nothing else, and empty it when no other app runs.
    pub fn at(path: PathBuf) -> Self {
        let lock = std::fs::create_dir_all(&path).and_then(|()| {
            let lock = File::create(path.join(Self::LOCK))?;
            if lock.try_lock().is_ok() {
                Self::empty(&path);
                lock.unlock()?;
            }
            lock.lock_shared()?;
            Ok(lock)
        });
        Self {
            path,
            _lock: lock.ok(),
        }
    }

    fn empty(path: &Path) {
        for left in std::fs::read_dir(path).into_iter().flatten().flatten() {
            if left.file_name() != Self::LOCK {
                let _ = std::fs::remove_file(left.path());
            }
        }
    }
}

/// A file there is to send.
pub struct Found {
    pub kind: Kind,
    path: PathBuf,
}

/// The files there are to send, in the order they go: the small ones that tell the most first.
/// `game_log` is where Stellaris's `error.log` would be.
pub fn find<R: Runtime>(app: &AppHandle<R>, game_log: Option<PathBuf>) -> Vec<Found> {
    let (own, before) = app.state::<Log>().newest_files();
    let (document, backup) = match held_within(app, DOCUMENT_WAIT) {
        Some(held) => (
            held.as_ref()
                .and_then(|session| session.path())
                .map(PathBuf::from),
            held.before_edits().map(PathBuf::from),
        ),
        None => (None, None),
    };
    [
        (Kind::Log, own),
        (Kind::PreviousLog, before),
        (Kind::GameLog, game_log),
        (Kind::Document, document),
        (Kind::Backup, backup),
    ]
    .into_iter()
    .filter_map(|(kind, path)| Some(Found { kind, path: path? }))
    .filter(|found| {
        std::fs::metadata(&found.path).is_ok_and(|meta| meta.is_file() && meta.len() > 0)
    })
    .collect()
}

impl Found {
    pub fn view(&self) -> Option<BugReportFile> {
        let length = std::fs::metadata(&self.path).ok()?.len();
        Some(BugReportFile {
            kind: self.kind,
            name: self.path.file_name()?.to_string_lossy().into_owned(),
            size: match self.kind {
                Kind::Log | Kind::PreviousLog | Kind::GameLog => length.min(MAX_LOG),
                Kind::Document | Kind::Backup => length,
            },
        })
    }

    /// Copy the file to a temporary one in `folder`. An upload can take minutes, and Windows would not let
    /// a save replace a file that is open all that time.
    pub fn copy(&self, folder: &Folder, log: &Log) -> io::Result<Attachment> {
        let mut file = File::open(&self.path)?;
        let mut copy = NamedTempFile::new_in(&folder.path)?;
        match self.kind {
            Kind::Document | Kind::Backup => {
                io::copy(&mut file, &mut copy)?;
            }
            Kind::Log | Kind::PreviousLog => copy.write_all(&end_of(file)?)?,
            Kind::GameLog => {
                let text = end_of(file)?;
                let text = log.redact(&String::from_utf8_lossy(&text));
                copy.write_all(last_lines(text.as_bytes()))?;
            }
        }
        copy.flush()?;
        let size = copy.as_file().metadata()?.len();
        Ok(Attachment {
            kind: self.kind,
            size,
            copy,
        })
    }
}

/// The whole lines in the last [`MAX_LOG`] bytes of `file`. A line cut in its middle could hold
/// half a path, which the player's name can't be found in.
fn end_of(mut file: File) -> io::Result<Vec<u8>> {
    let length = file.metadata()?.len();
    // One byte more tells whether the first line is whole.
    file.seek(SeekFrom::Start(length.saturating_sub(MAX_LOG + 1)))?;
    let mut end = Vec::new();
    file.take(MAX_LOG + 1).read_to_end(&mut end)?;
    let kept = last_lines(&end).len();
    end.drain(..end.len() - kept);
    Ok(end)
}

/// The whole lines at the end of `text` that fit in [`MAX_LOG`] bytes.
fn last_lines(text: &[u8]) -> &[u8] {
    let Some(over) = text.len().checked_sub(MAX_LOG as usize).filter(|&n| n > 0) else {
        return text;
    };
    let line_end = text[over - 1..].iter().position(|&byte| byte == b'\n');
    line_end.map_or(&[], |at| &text[over + at..])
}

/// A file on its way, as it was when the player pressed Send.
pub struct Attachment {
    pub kind: Kind,
    pub size: u64,
    copy: NamedTempFile,
}

impl Attachment {
    /// The file as a request's body, from its start. `on_read` is told how many bytes of it have
    /// been handed over so far.
    pub fn body(&self, on_read: impl Fn(u64) + Send + 'static) -> io::Result<reqwest::Body> {
        let mut file = self.copy.reopen()?;
        let (hand_over, pieces) = mpsc::channel(WAITING);
        tauri::async_runtime::spawn_blocking(move || {
            let mut read = 0;
            loop {
                let mut piece = vec![0; PIECE];
                let piece = file.read(&mut piece).map(|length| {
                    piece.truncate(length);
                    piece
                });
                let length = piece.as_ref().map_or(0, Vec::len);
                // The request is gone when nobody takes the piece.
                if hand_over.blocking_send(piece).is_err() || length == 0 {
                    return;
                }
                read += length as u64;
                on_read(read);
            }
        });
        Ok(reqwest::Body::wrap(Pieces {
            pieces,
            left: self.size,
        }))
    }
}

/// A body of a length known beforehand, read on another thread. An empty piece ends it.
struct Pieces {
    pieces: mpsc::Receiver<io::Result<Vec<u8>>>,
    left: u64,
}

impl http_body::Body for Pieces {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, io::Error>>> {
        self.pieces.poll_recv(cx).map(|piece| match piece? {
            Ok(piece) if piece.is_empty() => None,
            Ok(piece) => {
                self.left = self.left.saturating_sub(piece.len() as u64);
                Some(Ok(Frame::data(piece.into())))
            }
            Err(error) => Some(Err(error)),
        })
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(self.left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_log_keeps_the_whole_lines_at_its_end() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("error.log");
        let line = |i: usize| format!("{i:07} {}\n", "x".repeat(91));
        let write = |lines: usize| {
            let text: String = (0..lines).map(line).collect();
            std::fs::write(&path, text).unwrap();
            end_of(File::open(&path).unwrap()).unwrap()
        };
        assert_eq!(write(3).len(), 300);
        assert_eq!(write(20_000).len(), 2_000_000, "just fits");

        let end = write(20_001);
        assert_eq!(end.len(), 2_000_000);
        assert!(end.starts_with(line(1).as_bytes()));

        std::fs::write(
            &path,
            "y".repeat(50) + &(0..20_000).map(line).collect::<String>(),
        )
        .unwrap();
        let end = end_of(File::open(&path).unwrap()).unwrap();
        assert!(end.starts_with(line(1).as_bytes()), "the cut line goes");
        assert_eq!(end.len(), 1_999_900);
    }
}
