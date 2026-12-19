use std::path::Path;

use super::count_change_core::count_change_core;
use super::left_out_paths::left_out_paths;
use super::{count_layer_changes, read_layer_scope, PendingChangeCounts, ScopeVerdict};
use ::shared::git::default_vcs;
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
    let vcs = default_vcs();
    if let Some(layer) = read_layer_scope(reader, &vcs, root)? {
        let scope = std::cell::LazyCell::new(|| ::source_files::build_scope_ignore(root, scan, None));
        let in_scope = |path: &str| {
            ScopeVerdict::of(path, root, Some(&scan.overrides), &scope) == ScopeVerdict::InScope
        };
        if let Some(counts) = count_layer_changes(
            root,
            &vcs,
            &layer,
            &mut |paths| reader.files_by_paths(paths),
            &in_scope,
            &|| match crate::Vcs::is_sparse(&vcs, root) {
                Ok(false) => std::collections::HashSet::new(),
                _ => left_out_paths(&vcs, root),
            },
        )? {
            return Ok(counts);
        }
    }
    let left_out = left_out_paths(&vcs, root);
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
