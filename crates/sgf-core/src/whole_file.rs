//! Writing a small file of the app's own whole: a crash or a full disk leaves what was there.
//! [`crate::archive`] writes the player's saves, with a backup and its own checks.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use tempfile::NamedTempFile;

use crate::paths::folder_of;

/// Write `bytes` as the file at `path`, in place of one already there, making its folder.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    filled(path, bytes)?.persist(path)?;
    Ok(())
}

/// [`write()`], but a file already there stays and the answer is
/// [`io::ErrorKind::AlreadyExists`].
pub fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    filled(path, bytes)?.persist_noclobber(path)?;
    Ok(())
}

/// `bytes` on the disk in a temporary file beside `path`.
fn filled(path: &Path, bytes: &[u8]) -> io::Result<NamedTempFile> {
    let folder = folder_of(path);
    fs::create_dir_all(folder)?;
    let mut file = NamedTempFile::new_in(folder)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    Ok(file)
}
