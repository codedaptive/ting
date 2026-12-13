use builder_folder::{index_folder, is_rebuild_in_progress_in};
use builder_holds::{hold_indexed, HoldKey, ServiceShared, ServiceState};
use builder_protocol::EnsureOutcome;
use builder_seed::{discard_abandoned_index, is_abandoned_index};
use std::path::Path;
use std::sync::MutexGuard;
use store::location::database_path_in;

/// Discards the abandoned index of `root` in `folder` (None: the default folder; its key `HoldKey::of(root, folder)`)
/// with `discard_abandoned_index`, and `is_rebuild_in_progress_in`, another live process's `rebuild.pid` in that
/// folder, as its rebuild check. When the index is gone it answers the service lock, still held, so
/// the caller queues the seed or cold build that replaces the index before anyone else sees the root. `None`, with
/// nothing touched, when this builder holds `root` (`holds`) or has its seed, cold build or another discard under way
/// (`building`); `None` too whenever `discard_abandoned_index` refuses, the lock then released. A discard that removed
/// an index logs one line, before the lock is taken again.
///
/// Under the service lock, the checks pass and `root`'s key goes into `building` as a marker before the discard
/// touches anything; the discard itself (a SQLite open with a busy wait, a folder removal) runs with no lock held.
/// The marker is removed under the lock taken again after it. On success that lock is the one
/// answered and the announcement is made under it, so a waiter woken by the announcement (`seedWorktree` waiting on
/// `building`) runs only once the caller has dropped that lock, after it queued its job and put the key back in
/// `building` (unless the queue refused the job). Meanwhile `ensure`
/// answers `building` and no hold or open of `root` can start: a hold is only made under the lock, and `hold_root`
/// refuses a key in `building`, so an `open_job` (which takes `writer.pid` under the same lock) exists only for a
/// hold made before the marker, which the `holds` check refuses. That check is needed because
/// `try_acquire_writer_lock` answers Acquired for this process's own record, so the discard cannot see this
/// builder's own hold by its lock files alone.
pub(crate) fn discard_abandoned_root<'a>(
    shared: &'a ServiceShared,
    root: &Path,
    folder: Option<&str>,
) -> Option<MutexGuard<'a, ServiceState>> {
    let key = HoldKey::of(root, folder);
    let folder = key.folder.as_deref();
    {
        let mut state = shared.lock();
        if state.holds.contains_key(&key) || state.building.contains(&key) {
            return None;
        }
        state.building.insert(key.clone());
    }
    let had_index = database_path_in(root, index_folder(folder).as_deref()).exists();
    let discarded = discard_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder);
    if discarded && had_index {
        shared.log(&format!("Discarded the unfinished index of {} (its build was killed).", root.display()));
    }
    let mut state = shared.lock();
    state.building.remove(&key);
    if discarded {
        shared.notify();
        return Some(state);
    }
    drop(state);
    shared.notify();
    None
}

/// Judges `root`'s index in `key`'s folder again after it was not discarded as abandoned: `building` while its seed, cold build or another
/// discard is under way here (`building`); else `none` while the index is still judged abandoned, keeping it; else,
/// the index no longer abandoned (a live process or a rebuild took it), it is held (`hold_indexed`). The fork answers
/// `none` for every refusal (`4fdda779 seed.ts:1067, 1104`).
pub(crate) fn refused_discard_outcome(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    if shared.lock().building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    let folder = key.folder.as_deref();
    if is_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder) {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    hold_indexed(shared, root, key)
}
