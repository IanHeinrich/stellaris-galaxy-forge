//! `.sav` container I/O: a zip with two deflated members, `gamestate` then `meta`.

mod meta;
mod read;
mod replace;
mod settings;
mod temp_file;
mod write;

use std::io;
use std::path::{Path, PathBuf};

use zip::result::ZipError;

use crate::cst::CstError;
use crate::message::Message;
use crate::scan::ScanError;
pub use meta::{MetaFlag, SaveMeta, parse_meta, read_meta_only};
pub use read::{RawSave, UnpackLimits, read_sav, read_sav_within};
pub(crate) use read::{check_sav_bytes, read_sav_bytes};
pub(crate) use replace::{DiskStamp, not_saved, patiently, persist_new, refuses_replacing};
pub use replace::{Place, Written};
pub(crate) use settings::galaxy_settings;
pub use settings::{GalaxySettings, read_galaxy_settings, read_galaxy_settings_within};
pub(crate) use temp_file::{clear_left_behind, plain_temp_beside, temp_beside};
pub(crate) use write::write_bytes_with;
pub use write::{write_sav, write_sav_with, write_text_with};

/// How often write progress is reported, in bytes.
const STEP: usize = 1 << 20;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The file at `path` could not be read.
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    /// The system stopped the write, so what is at `path` was not touched.
    NotSaved {
        path: PathBuf,
        stopped: Stopped,
        #[source]
        source: io::Error,
        /// Whether the file there was found as it was before the write.
        stands: bool,
        /// Whether a session holds unsaved edits.
        edits: bool,
    },
    /// Something else wrote the file at `path` during the write, so it was left alone.
    ChangedOnDisk {
        path: PathBuf,
        /// As in [`Self::NotSaved`].
        edits: bool,
    },
    /// The file at `path` was read, and is not a whole save. The message carries `detail` as an
    /// argument its text leaves out: it is for the log.
    Damaged {
        path: PathBuf,
        detail: Message,
    },
    /// `member` inflates past its [`UnpackLimits`], or says it does, or the block read from it
    /// is far larger than the game writes.
    TooLarge {
        path: PathBuf,
        member: &'static str,
    },
    /// The file written beside `path` did not read back as written, or failed the format's
    /// check, so it replaced nothing.
    Unverified {
        path: PathBuf,
        detail: Message,
    },
    Meta(#[from] ScanError),
    MetaField(&'static str),
    Galaxy {
        path: PathBuf,
        #[source]
        source: CstError,
    },
}

/// What kept a file from being written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    InUse,
    /// The file written to take the old one's place is what another program has open.
    NewFileInUse,
    ReadOnly,
    NoRoom,
    FolderMissing,
    /// Anything else, told in the system's own words.
    Other,
}

impl Stopped {
    fn message(self) -> Message {
        Message::new(match self {
            Self::InUse => "errors.archive.not_saved.in_use",
            Self::NewFileInUse => "errors.archive.not_saved.new_file_in_use",
            Self::ReadOnly => "errors.archive.not_saved.read_only",
            Self::NoRoom => "errors.archive.not_saved.no_room",
            Self::FolderMissing => "errors.archive.not_saved.folder_missing",
            Self::Other => "errors.archive.not_saved.other",
        })
    }
}

/// What a write that failed left, as the sentence that ends its message.
fn left(stands: bool, edits: bool) -> Message {
    Message::new(match (stands, edits) {
        (true, true) => "errors.archive.left.file_and_edits",
        (true, false) => "errors.archive.left.file",
        (false, true) => "errors.archive.left.edits",
        (false, false) => "errors.archive.left.nothing",
    })
}

impl Error {
    /// This failure, of a session that holds unsaved edits.
    pub(crate) fn with_edits_open(mut self) -> Self {
        if let Self::NotSaved { edits, .. } | Self::ChangedOnDisk { edits, .. } = &mut self {
            *edits = true;
        }
        self
    }

    /// The failure as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::Io { path, source } => Message::new("errors.archive.io")
                .arg("path", path.display().to_string())
                .arg("detail", source.to_string()),
            Self::NotSaved {
                path,
                stopped,
                source,
                stands,
                edits,
            } => stopped
                .message()
                .arg("path", path.display().to_string())
                .arg("detail", source.to_string())
                .arg("left", left(*stands, *edits)),
            Self::ChangedOnDisk { path, edits } => Message::new("errors.archive.not_saved.changed")
                .arg("path", path.display().to_string())
                .arg("left", left(false, *edits)),
            Self::Damaged { path, detail } => Message::new("errors.archive.damaged")
                .arg("path", path.display().to_string())
                .arg("detail", detail),
            Self::TooLarge { path, .. } => {
                Message::new("errors.archive.too_large").arg("path", path.display().to_string())
            }
            Self::Unverified { path, detail } => Message::new("errors.archive.unverified")
                .arg("path", path.display().to_string())
                .arg("detail", detail),
            Self::Meta(e) => Message::new("errors.archive.meta").arg("error", e.message()),
            Self::MetaField(field) => {
                Message::new("errors.archive.meta_field").arg("field", *field)
            }
            Self::Galaxy { path, source } => Message::new("errors.archive.galaxy")
                .arg("path", path.display().to_string())
                .arg("error", source.message()),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

/// The refusal of the file at `path`, which could be read and is no whole save.
pub(crate) fn damaged(path: &Path, detail: Message) -> Error {
    Error::Damaged {
        path: path.to_path_buf(),
        detail,
    }
}

fn zip_io(source: ZipError) -> io::Error {
    match source {
        ZipError::Io(source) => source,
        other => io::Error::other(other),
    }
}
