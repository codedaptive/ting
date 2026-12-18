use std::path::Path;

use super::count_change_core::count_change_core;
use super::left_out_paths::left_out_paths;
use super::PendingChangeCounts;
use ::source_files::ScanConfig;
use ::store::IndexRead;
use ::store::StoreError;
use ::store::SyncReads;

pub fn count_changes_since_index<R: IndexRead + SyncReads + ?Sized>(
    root: &Path,
    reader: &R,
    scan: &ScanConfig,
) -> Result<PendingChangeCounts, StoreError> {
    let left_out = left_out_paths(&::shared::git::default_vcs(), root);
    count_change_core(root, reader, scan, &left_out, |_| Ok(()))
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
