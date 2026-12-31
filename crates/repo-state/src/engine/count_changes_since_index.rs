use std::path::Path;

#[cfg(test)]
use super::count_change_core::count_change_core;
#[cfg(test)]
use super::held_in_folder;
use super::{count_pending_changes_report, PendingChangeCounts};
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
    Ok(count_pending_changes_report(root, reader, scan, None)?.counts)
}

#[cfg(test)]
pub(super) fn count_changes_since_index_with_phases<R: IndexRead + SyncReads + ?Sized>(
    root: &Path,
    reader: &R,
    scan: &ScanConfig,
    hook: super::measurement_phase::PhaseHook,
) -> Result<super::PendingChangeReport, StoreError> {
    let stop = super::measurement_stop::MeasurementStop::default();
    let vcs = ::shared::git::default_vcs();
    let sparse_unread = std::cell::Cell::new(false);
    let held = super::count_held::count_held(held_in_folder(&vcs, root), &sparse_unread);
    let counts = count_change_core(root, reader, scan, &held, |phase| {
        super::measurement_phase::observe(phase, &stop, &Some(hook.clone()));
        Ok(())
    })?;
    Ok(super::PendingChangeReport { counts, sparse_unread: sparse_unread.get() })
}
