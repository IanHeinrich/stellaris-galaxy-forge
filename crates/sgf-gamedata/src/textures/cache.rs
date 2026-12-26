//! The baked textures kept on disk: written so that no reader meets half a file, kept while they
//! are in use and deleted once nobody has asked for them in a month.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

/// A cached PNG nobody has asked for in this long is deleted at start-up.
const CACHE_MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// A cache hit renews the file once it is this old, so a texture in use is never pruned.
const CACHE_RENEW_AFTER: Duration = Duration::from_secs(24 * 60 * 60);

/// Deletes the `.png` files directly inside `dir` that were last used more than [`CACHE_MAX_AGE`]
/// ago, and the `.tmp` files of writes that were cut off as long ago.
pub(super) fn prune(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let unused_since = entry
            .metadata()
            .ok()
            .filter(|meta| meta.is_file())
            .and_then(|meta| meta.modified().ok())
            .and_then(|modified| SystemTime::now().duration_since(modified).ok());
        if (path.extension()).is_some_and(|ext| ext == "png" || ext == "tmp")
            && unused_since.is_some_and(|age| age > CACHE_MAX_AGE)
        {
            let _ = fs::remove_file(path);
        }
    }
}

/// Stamps a cache file as used now when its last stamp is a day old.
pub(super) fn renew(path: &Path) {
    let stale = fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age > CACHE_RENEW_AFTER);
    if stale {
        let _ = fs::File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(SystemTime::now()));
    }
}

/// A cache write that fails leaves nothing behind and is not an error. Each write has a
/// temporary file of its own, so two threads baking one key never write into the same file.
pub(super) fn write_atomically(path: &Path, bytes: &[u8]) {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let Some(dir) = path.parent() else {
        return;
    };
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    let tmp = dir.join(format!(
        ".{}.{}.{}.tmp",
        path.file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default(),
        std::process::id(),
        WRITES.fetch_add(1, Ordering::Relaxed)
    ));
    let written = fs::write(&tmp, bytes).and_then(|()| fs::rename(&tmp, path));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
}
