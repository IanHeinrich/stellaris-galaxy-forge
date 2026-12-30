//! Writing a small file whole: a crash or a full disk leaves what was there.
//! [`crate::archive`] writes the player's saves, with a backup and its own checks.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use tempfile::NamedTempFile;

use crate::archive::{patiently, persist_new, plain_temp_beside, refuses_replacing, temp_beside};
use crate::paths::folder_of;

/// Write `bytes` as the app's own file at `path`, in place of one already there, making its
/// folder.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(folder_of(path))?;
    replace(path, filled(temp_beside(path)?, bytes)?)
}

/// Write `bytes` as the app's own file at `path`, in a folder that is there. A file already
/// there stays and the answer is [`io::ErrorKind::AlreadyExists`].
pub fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    persist_new(filled(temp_beside(path)?, bytes)?, path)?;
    Ok(())
}

/// Write `bytes` as the player's file at `path`, in a folder that is there. It has the
/// permissions of the file it takes the place of, or of any new one.
pub fn write_out(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let file = filled(plain_temp_beside(path)?, bytes)?;
    #[cfg(unix)]
    if let Ok(stood) = fs::metadata(path) {
        // Some file systems have no permissions to set.
        let _ = file.as_file().set_permissions(stood.permissions());
    }
    replace(path, file)
}

/// `file` with `bytes` in it, on the disk.
fn filled(mut file: NamedTempFile, bytes: &[u8]) -> io::Result<NamedTempFile> {
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    Ok(file)
}

fn replace(path: &Path, file: NamedTempFile) -> io::Result<()> {
    if refuses_replacing(path) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let mut file = file.into_temp_path();
    patiently(|| fs::rename(&file, path))?;
    file.disable_cleanup(true);
    Ok(())
}
