//! The temp file a write is built in, beside the file it will take the place of, and clearing away
//! the ones that crashes left.

use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;
use std::time::Duration;

use tempfile::{Builder, NamedTempFile};

use crate::paths::folder_of;

/// What the name of every temp file made here starts with, before [`TEMP_RANDOM`] letters and
/// digits. A crash leaves the file behind, and [`clear_left_behind`] knows it by this name.
const TEMP_PREFIX: &str = ".galaxy-forge-tmp-";

const TEMP_RANDOM: usize = 6;

/// How long a temp file stands before it is taken for one a crash left. No save runs as long.
const LEFT_BEHIND: Duration = Duration::from_secs(24 * 60 * 60);

/// An empty temp file beside `path`, for the player's eyes only, deleted when it drops.
pub(crate) fn temp_beside(path: &Path) -> io::Result<NamedTempFile> {
    #[cfg_attr(not(unix), expect(unused_mut))]
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    temp_opened(path, options)
}

/// [`temp_beside`], but with the permissions any new file gets.
pub(crate) fn plain_temp_beside(path: &Path) -> io::Result<NamedTempFile> {
    temp_opened(path, OpenOptions::new())
}

fn temp_opened(path: &Path, mut options: OpenOptions) -> io::Result<NamedTempFile> {
    options.read(true).write(true).create_new(true);
    let mut code = None;
    // Opened here because the crate marks its own as temporary, which the swap would keep, and
    // names the temp file in what it says went wrong.
    let made = Builder::new()
        .prefix(TEMP_PREFIX)
        .rand_bytes(TEMP_RANDOM)
        .make_in(folder_of(path), |at| {
            options.open(at).inspect_err(|e| code = e.raw_os_error())
        });
    made.map_err(|e| code.map_or(e, io::Error::from_raw_os_error))
}

/// Delete the temp files that crashes left in the folder of `path`; best effort. Only a file
/// named exactly as [`temp_beside`] names one, and last written over a day ago, is deleted.
pub(crate) fn clear_left_behind(path: &Path) {
    let Ok(entries) = fs::read_dir(folder_of(path)) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        if !name.to_str().is_some_and(is_temp_name) {
            continue;
        }
        let path = entry.path();
        // The folder's own listing can hold an old time for a file still being written.
        let old = fs::symlink_metadata(&path).is_ok_and(|meta| {
            let age = meta.modified().map(|at| at.elapsed().unwrap_or_default());
            meta.is_file() && age.is_ok_and(|age| age > LEFT_BEHIND)
        });
        if old {
            let _ = fs::remove_file(path);
        }
    }
}

fn is_temp_name(name: &str) -> bool {
    name.strip_prefix(TEMP_PREFIX).is_some_and(|random| {
        random.len() == TEMP_RANDOM && random.bytes().all(|b| b.is_ascii_alphanumeric())
    })
}
