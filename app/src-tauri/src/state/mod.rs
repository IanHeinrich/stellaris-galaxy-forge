//! What the shell keeps between commands, each behind a lock of its own.

pub mod backups;
pub mod document;
pub mod game_data;
pub mod saved_systems;

use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

/// [`relock`], or `None` when `mutex` is still held after `wait`.
pub(crate) fn relock_within<T>(mutex: &Mutex<T>, wait: Duration) -> Option<MutexGuard<'_, T>> {
    let deadline = Instant::now() + wait;
    loop {
        match mutex.try_lock() {
            Ok(guard) => return Some(guard),
            Err(TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(TryLockError::WouldBlock) if Instant::now() >= deadline => return None,
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(10)),
        }
    }
}

/// `mutex` locked, taking it back from a holder that panicked: every value kept here stays
/// whole between statements.
pub(crate) fn relock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}
