//! `InFlight`: the sync that is running.

use std::collections::BTreeSet;

/// The paths the running sync was given (`None` for a full sync) and when it began, wall clock: what `finish`
/// clears pending files against and `pending_files` marks `indexing` by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct InFlight {
    pub(super) paths: Option<BTreeSet<String>>,
    pub(super) started_ms: i64,
}
