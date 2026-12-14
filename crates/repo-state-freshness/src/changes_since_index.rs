//! Read-only status counts shared by overlapping calls on one lexically resolved root.

use std::path::Path;

use super::bounded_measurement::bounded_measurement;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_root::measurement_root;
use super::measurement_worker::{measurement_worker, MeasurementHook};
use super::{ChangesSinceIndexOptions, PendingChangeCounts};
use graph_api::ProjectGraph;
use ::store::StoreError;

pub(super) static ACTIVE_MEASUREMENTS: MeasurementRegistry = MeasurementRegistry::new();

/// The fork's status count (`measurePendingChanges` over `getChangedFiles`): added, modified and removed files
/// against the index, using discovery settings and full content hashes. A discovered file lost before its read
/// is removed when indexed (and not counted otherwise); one whose read fails otherwise is skipped; an indexed file
/// absent from discovery is removed.
///
/// Overlapping calls on the same lexically resolved root share the first pending call's scan, index path, deadline
/// and answer, even if later options specify zero. Completed answers are not cached. One caller receives an original
/// Store error; other sharers receive `StoreError::Unreadable` with the pinned index path and original Display.
///
/// The worker owns a reader opened from `store.layer_id().path()`, without index-record writes, healing or migration; SQLite
/// may create WAL/shared-memory files. `Ok(None)` is unknown, never a partial count: the deadline expired, two live
/// workers occupy the slots for a new root, shutdown intervened, root resolution failed, or the worker could not start
/// or exited without an answer. The default bound is set by `set_default_measurement_timeout` (initially eight seconds)
/// and excludes the wait for the registry lock. If the root resolves and shutdown is not in progress, an unshared zero
/// budget samples the clock once after the registry step and returns unknown without starting work. Blocking native
/// work does not postpone the caller's deadline. A timed-out worker checks for stop before work, after reader open,
/// after tracked hashes, after discovery and before each candidate; its slot stays held until true thread exit,
/// including final delivery.
pub fn changes_since_index(
    root: &Path,
    store: &dyn ProjectGraph,
    options: &ChangesSinceIndexOptions<'_>,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    measure(root, store, options, MeasurementHook::default())
}

fn measure(
    root: &Path,
    store: &dyn ProjectGraph,
    options: &ChangesSinceIndexOptions<'_>,
    hook: MeasurementHook,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    let Ok(root) = measurement_root(root) else {
        return Ok(None);
    };
    let database = store.layer_id().path().to_path_buf();
    let scan = options.scan.clone();
    let (worker_root, worker_database) = (root.clone(), database.clone());
    bounded_measurement(
        &ACTIVE_MEASUREMENTS,
        &root,
        &database,
        options.timeout,
        options.clock,
        move |progress, stop| {
            measurement_worker(&worker_root, &worker_database, &scan, progress, stop, hook)
        },
    )
}

#[cfg(any(debug_assertions, feature = "test-support"))]
pub fn changes_since_index_with_phases(
    root: &Path,
    store: &dyn ProjectGraph,
    options: &ChangesSinceIndexOptions<'_>,
    hook: super::measurement_phase::PhaseHook,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    measure(root, store, options, Some(hook))
}
