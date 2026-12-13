//! `synced_fresh_wait`: the bounded `fresh` wait over a supplied measurement, syncing one root through a `FreshSync`.

use std::path::Path;
use std::time::Duration;

use ::server_core::protocol::{FreshSync, FreshSyncError};

use crate::{wait_for_fresh, FreshWait};

/// `wait_for_fresh` with each sync of `root` going through `FreshSync::sync_within`, passed the time left before
/// the deadline; with no handle it only measures, as a read-only session. The bound holds only for a handle that
/// races its sync: the trait's default `sync_within` calls `sync_now`, which blocks until the sync ends.
pub(super) fn synced_fresh_wait(
    root: &Path,
    measure: &mut dyn FnMut() -> Option<usize>,
    fresh_sync: Option<&dyn FreshSync>,
    timeout_ms: u64,
    poll_ms: u64,
    clock_ms: &dyn Fn() -> u64,
    sleep_ms: &mut dyn FnMut(u64),
) -> FreshWait {
    let mut sync_root = fresh_sync.map(|handle| move |within: Duration| handle.sync_within(root, within));
    wait_for_fresh(
        measure,
        sync_root.as_mut().map(|sync| sync as &mut dyn FnMut(Duration) -> Result<usize, FreshSyncError>),
        timeout_ms,
        poll_ms,
        clock_ms,
        sleep_ms,
    )
}
