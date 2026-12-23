//! A folder the running copies of the app share, and how each knows whether another one runs.

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

const LOCK: &str = "lock";

pub struct SharedFolder {
    path: PathBuf,
    /// Each running copy holds a share of the lock, so that none deletes the files of another.
    _lock: Option<File>,
}

impl SharedFolder {
    /// Use `path`, a folder for nothing else. When no other copy runs, delete the files in it that
    /// are `left_over`.
    pub fn at(path: PathBuf, left_over: impl Fn(&Path) -> bool) -> Self {
        let lock = std::fs::create_dir_all(&path).and_then(|()| {
            let lock = File::create(path.join(LOCK))?;
            if lock.try_lock().is_ok() {
                Self::tidy(&path, left_over);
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

    fn tidy(path: &Path, left_over: impl Fn(&Path) -> bool) {
        for file in std::fs::read_dir(path).into_iter().flatten().flatten() {
            if file.file_name() != LOCK && left_over(&file.path()) {
                let _ = std::fs::remove_file(file.path());
            }
        }
    }

    /// Whether a running copy uses the folder at `path`.
    pub fn in_use(path: &Path) -> bool {
        let Ok(lock) = File::open(path.join(LOCK)) else {
            return false;
        };
        match lock.try_lock() {
            Err(TryLockError::WouldBlock) => true,
            Ok(()) | Err(TryLockError::Error(_)) => {
                let _ = lock.unlock();
                false
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}
