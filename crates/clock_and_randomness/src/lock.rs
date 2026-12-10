//! Locking without a panic: a poisoned lock is still read (ENG-3.2).

use std::sync::{Mutex, MutexGuard, PoisonError};

/// Locks `mutex`, taking its value even when a thread panicked while holding it: every value
/// this crate keeps behind a lock stays valid between two statements.
pub(crate) fn lock<Value>(mutex: &Mutex<Value>) -> MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
