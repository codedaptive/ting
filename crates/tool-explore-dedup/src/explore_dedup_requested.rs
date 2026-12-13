//! Whether this explore call asked for dedup: the thread's `with_explore_dedup` setting when one is in force, else the
//! process environment's `CCTING_EXPLORE_DEDUP`. A value that is not Unicode is off.
use std::ffi::OsStr;

use crate::explore_dedup_enabled::explore_dedup_enabled;
use crate::with_explore_dedup::EXPLORE_DEDUP_OVERRIDE;

/// The dedup opt-in for the call running on this thread.
pub fn explore_dedup_requested() -> bool {
    let value = EXPLORE_DEDUP_OVERRIDE
        .with(|cell| cell.borrow().clone())
        .unwrap_or_else(|| std::env::var_os("CCTING_EXPLORE_DEDUP"));
    explore_dedup_enabled(value.as_deref().and_then(OsStr::to_str))
}
