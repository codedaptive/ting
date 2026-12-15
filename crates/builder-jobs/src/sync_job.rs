use crate::index_sync::{index_sync, nothing_synced};
use crate::layer::{layer_catch_up, lock_unavailable};
use builder_folder::mark_writer_ready_in;
use builder_holds::{HoldKey, ServiceShared};
use builder_queue::{JobKind, QueuedJob};
use builder_registry::project_layer_of;
use index_data::ProjectKind;
use index_sync::SyncResult;
use std::path::Path;
use watch_sync_errors::WatchSyncError;

/// Syncs the held index of the job's root in the job's folder (its `HoldKey`; every lock file and index below is that
/// folder's). Refused when the hold was released or is another process's, and `LockUnavailable` when
/// another process owns the root's writes now. A catch-up that ran marks `writer.pid` ready, as the fork's does.
///
/// A layer root (an overlay layer record, `project_layer_of`) is caught up with `layer_catch_up`, which rebuilds a
/// current overlay for every kind but a catch-up; its sync (or an empty successful result when none ran) is the
/// job's result, and the hold's store and search writer are not used. A held store that is an overlay while the root
/// has no layer record any more (it was unregistered while held) fails the job with nothing written.
///
/// An index root syncs with this job's retained store and search writer, git state on: a `watch-sync` the paths it
/// names (`sync_project_with_store`), every other kind (and a `watch-sync` with no paths) through `sync_base`, which
/// folds in what landed since the recorded commit and the uncommitted paths when it can and syncs the whole tree when
/// it cannot. Before the job's first write it takes the hold's writer, or opens and checks one against the store
/// (`take_hold_search`), so the check sees the content revision the last job left; the shared composition compacts a
/// healthy sidecar delta when due and discards one that fell behind the store. This job returns a healthy writer to its
/// original hold only if that generation remains open (`put_back_search`). Sidecar failures are warnings, never failed
/// syncs; the job logs result warnings and failed-discard diagnostics, since no reply carries them.
pub(crate) fn sync_job(shared: &ServiceShared, job: &QueuedJob) -> Result<SyncResult, WatchSyncError> {
    let path = Path::new(&job.root);
    let key = HoldKey::of(path, job.folder.as_deref());
    let folder = key.folder.as_deref();
    let held = {
        let state = shared.lock();
        let hold = state.holds.get(&key).filter(|hold| !hold.closed && hold.owner);
        hold.and_then(|hold| Some((hold.store.clone()?, hold.generation)))
    };
    let Some((store, generation)) = held else {
        return Err(WatchSyncError::Failed(format!("{} was released by the index builder", job.root)));
    };
    if let Some(busy) = lock_unavailable(path, folder) {
        return Err(busy);
    }
    let layer = project_layer_of(&shared.options.state_dir, path).filter(|layer| layer.kind == ProjectKind::Overlay);
    let result = match layer {
        Some(layer) => {
            layer_catch_up(shared, path, folder, &layer, job.kind != JobKind::CatchUp)?.1.unwrap_or_else(nothing_synced)
        }
        None => index_sync(shared, job, &key, &store, generation)?,
    };
    if job.kind == JobKind::CatchUp {
        if let Err(e) = mark_writer_ready_in(path, folder) {
            shared.log(&format!("could not mark the writer of {} ready: {e}", job.root));
        }
        let changed = result.added.len() + result.modified.len() + result.removed.len();
        if changed > 0 {
            shared.log(&format!("Caught up {changed} file(s) changed since last run in {}", job.root));
        }
    }
    result.warnings.iter().for_each(|warning| shared.log(&format!("{}: {warning}", job.root)));
    Ok(result)
}
