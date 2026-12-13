//! The explore dedup setting chosen per call on one thread. The builder otherwise reads `CCTING_EXPLORE_DEDUP` from
//! the process environment, which every thread shares; tests and embedders that need a setting for one call choose it
//! here, without writing the environment or starting a child process.
use std::cell::RefCell;
use std::ffi::{OsStr, OsString};

thread_local! {
    /// This thread's override: `None` defers to the environment; `Some(None)` is the setting unset.
    pub(super) static EXPLORE_DEDUP_OVERRIDE: RefCell<Option<Option<OsString>>> = const { RefCell::new(None) };
}

/// Puts the previous override back when dropped, so a panicking body cannot leave its setting on the thread.
struct RestoreOverride(Option<Option<OsString>>);

impl Drop for RestoreOverride {
    fn drop(&mut self) {
        EXPLORE_DEDUP_OVERRIDE.with(|cell| cell.replace(self.0.take()));
    }
}

/// Runs `body` with the dedup setting `value` (None = unset) on this thread only, whatever the process environment
/// holds, then restores the thread's previous setting, also when `body` panics. Calls nest.
pub fn with_explore_dedup<R>(value: Option<&OsStr>, body: impl FnOnce() -> R) -> R {
    let previous = EXPLORE_DEDUP_OVERRIDE.with(|cell| cell.replace(Some(value.map(OsStr::to_os_string))));
    let _restore = RestoreOverride(previous);
    body()
}
