//! Poison-tolerant acquisition shared by the process slot and tests/cli's `process_slot_tests`.

use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

enum ProcessSlot<'a> {
    Alone {
        _held: RwLockWriteGuard<'a, ()>,
    },
    Shared {
        _held: RwLockReadGuard<'a, ()>,
    },
}

/// The acquisition `process_slot` uses, with a lock parameter so tests/cli's `process_slot_tests` can use test-local locks.
/// A server test's queued writer on the global slot could hold the second reader: std's RwLock does not
/// promise to admit a new reader while a writer waits.
#[must_use]
pub(crate) fn hold_slot(lock: &RwLock<()>, alone: bool) -> impl Sized + '_ {
    if alone {
        ProcessSlot::Alone {
            _held: lock.write().unwrap_or_else(PoisonError::into_inner),
        }
    } else {
        ProcessSlot::Shared {
            _held: lock.read().unwrap_or_else(PoisonError::into_inner),
        }
    }
}
