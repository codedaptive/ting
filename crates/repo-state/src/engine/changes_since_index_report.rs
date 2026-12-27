use std::path::Path;

use super::bounded_measurement::bounded_measurement;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_root::measurement_root;
use super::measurement_worker::{measurement_worker, MeasurementHook};
use super::{ChangesSinceIndexOptions, PendingChangeReport};
use ::store::Store;
use ::store::StoreError;

pub(super) static ACTIVE_MEASUREMENTS: MeasurementRegistry = MeasurementRegistry::new();

pub fn changes_since_index_report(
    root: &Path,
    store: &Store,
    options: &ChangesSinceIndexOptions<'_>,
) -> Result<Option<PendingChangeReport>, StoreError> {
    measure(root, store, options, MeasurementHook::default())
}

fn measure(
    root: &Path,
    store: &Store,
    options: &ChangesSinceIndexOptions<'_>,
    hook: MeasurementHook,
) -> Result<Option<PendingChangeReport>, StoreError> {
    let Ok(root) = measurement_root(root) else {
        return Ok(None);
    };
    let database = store.path().to_path_buf();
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

#[cfg(test)]
pub(super) fn changes_since_index_with_phases(
    root: &Path,
    store: &Store,
    options: &ChangesSinceIndexOptions<'_>,
    hook: super::measurement_phase::PhaseHook,
) -> Result<Option<PendingChangeReport>, StoreError> {
    measure(root, store, options, Some(hook))
}
