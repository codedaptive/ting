use crate::rehold_root::rehold_root;
use builder_folder::{read_writer_lock_in, release_writer_lock_in, try_acquire_writer_lock_in};
use builder_holds::{hold_root, release_hold, HoldKey, HoldPhase, HoldResult, ServiceShared, ServiceState};
use host_lock_writer::{WriterAcquire, WRITER_LOCK_FILE};
use host_lock_rebuild::REBUILD_LOCK_FILE;
use std::path::Path;

/// The writer-lock mode of the `rebuild.pid` this call takes.
const REGISTER_LOCK_MODE: &str = "register";

/// Holds `root`'s index in `folder` (None: the default folder; every lock file, hold and index below is that
/// folder's) (`hold_root`, asked again while it answers `Opening`, with no deadline, until the service stops), then
/// closes its index with `writer.pid` kept: the hold must be this process's to write (`Held`, owner, not being
/// released). Takes `rebuild.pid` (so no other process's reader opens the root), puts the root in `building` (so this
/// builder's `ensure` answers `building` and no hold of it starts), and lets go of the hold without freeing
/// `writer.pid` (`release_hold`). On `Ok` the root's index is closed in this builder, and `writer.pid` and
/// `rebuild.pid` name this process; the caller drops the index and then builds it again (`index_root`) or calls `rehold_root`.
///
/// "the index of <root> is in use" (with a failed open's message after it) when the root is rebuilding, failed to
/// open, is another process's to write, its hold went away, the service is stopping, or another process holds
/// `rebuild.pid`: nothing is taken. When the index stays open elsewhere after the release, or `writer.pid` is no longer
/// this process's (a `release` of the root came meanwhile), the index is never dropped: the root is held again
/// (`rehold_root`) and the same error returned.
pub fn close_held_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> Result<(), String> {
    let key = HoldKey::of(root, folder);
    let folder = key.folder.as_deref();
    let in_use = |detail: &str| format!("the index of {} is in use{detail}", key.root);
    let mut answer = hold_root(shared, root, folder);
    while answer == HoldResult::Opening && !shared.lock().stopping {
        answer = hold_root(shared, root, folder);
    }
    if let HoldResult::Failed(message) = answer {
        return Err(in_use(&format!(": {message}")));
    }
    if !own_hold(&shared.lock(), &key) {
        return Err(in_use(""));
    }
    let rebuild = try_acquire_writer_lock_in(root, folder, REGISTER_LOCK_MODE, REBUILD_LOCK_FILE);
    if !matches!(rebuild, Ok(WriterAcquire::Acquired { .. })) {
        return Err(in_use(""));
    }
    {
        let mut state = shared.lock();
        if !own_hold(&state, &key) {
            drop(state);
            release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
            return Err(in_use(""));
        }
        state.building.insert(key.clone());
    }
    shared.notify();
    let writer_ours =
        || read_writer_lock_in(root, folder, WRITER_LOCK_FILE).is_some_and(|w| w.pid == std::process::id());
    if !release_hold(shared, &key, false) || !writer_ours() {
        rehold_root(shared, root, folder);
        return Err(in_use(""));
    }
    Ok(())
}

/// Whether the hold of `key` is this process's to write and not being released, with the service not stopping.
fn own_hold(state: &ServiceState, key: &HoldKey) -> bool {
    !state.stopping
        && state.holds.get(key).is_some_and(|hold| hold.phase == HoldPhase::Held && hold.owner && !hold.closed)
}
