use std::path::Path;

#[cfg(test)]
use super::count_change_core::count_change_core;
#[cfg(test)]
use super::left_out_paths::left_out_paths;
use super::{count_pending_changes, PendingChangeCounts};
use ::source_files::ScanConfig;
#[cfg(test)]
use ::store::IndexRead;
use ::store::StoreError;
#[cfg(test)]
use ::store::SyncReads;

pub fn count_changes_since_index(
    root: &Path,
    reader: &::store::Store,
    scan: &ScanConfig,
) -> Result<PendingChangeCounts, StoreError> {
    count_pending_changes(root, reader, scan, None)
}

#[cfg(test)]
pub(super) fn count_changes_since_index_with_phases<R: IndexRead + SyncReads + ?Sized>(
    root: &Path,
    reader: &R,
    scan: &ScanConfig,
    hook: super::measurement_phase::PhaseHook,
) -> Result<PendingChangeCounts, StoreError> {
    let stop = super::measurement_stop::MeasurementStop::default();
    let left_out = left_out_paths(&::shared::git::default_vcs(), root);
    count_change_core(root, reader, scan, &left_out, |phase| {
        super::measurement_phase::observe(phase, &stop, &Some(hook.clone()));
        Ok(())
    })
}
