use std::cell::LazyCell;
use std::collections::HashSet;
use std::path::Path;

use super::count_change_core::count_change_core;
use super::head_at_recorded::head_at_recorded;
use super::{
    count_layer_changes, count_plain_changes, count_recorded_changes, left_out_paths,
    read_layer_scope, read_plain_scope, PendingChangeCounts, ScopeVerdict,
};
use crate::Vcs;
use ::shared::git::default_vcs;
use ::source_files::{build_scope_ignore, is_source_file, ScanConfig};
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::StoreError;

pub fn count_pending_changes(
    root: &Path,
    reader: &::store::Store,
    scan: &ScanConfig,
    watched: Option<&[String]>,
) -> Result<PendingChangeCounts, StoreError> {
    let vcs = default_vcs();
    let scope = LazyCell::new(|| build_scope_ignore(root, scan, None));
    let in_scope = |path: &str| {
        is_source_file(path, Some(&scan.overrides), Some(root))
            && ScopeVerdict::of(path, root, Some(&scan.overrides), &scope) == ScopeVerdict::InScope
    };
    let left_out = || match Vcs::is_sparse(&vcs, root) {
        Ok(false) => HashSet::new(),
        _ => left_out_paths(&vcs, root),
    };
    let mut records_of = |paths: &[&str]| reader.files_by_paths(paths);
    if let Some(pending) = watched {
        let recorded = reader.own_metadata(INDEXED_AT_COMMIT_KEY)?;
        if head_at_recorded(&vcs, root, recorded.as_deref()) {
            if let Some(counts) =
                count_recorded_changes(root, pending, &mut records_of, &in_scope, &left_out)?
            {
                return Ok(counts);
            }
        }
    }
    let include_free = scan.include.is_empty() && scan.include_ignored.is_empty();
    if let Some(layer) = read_layer_scope(reader, &vcs, root)?.filter(|_| include_free) {
        if let Some(counts) =
            count_layer_changes(root, &vcs, &layer, &mut records_of, &in_scope, &left_out)?
        {
            return Ok(counts);
        }
    }
    if let Some(plain) = read_plain_scope(reader, &vcs, root, scan)? {
        if let Some(counts) =
            count_plain_changes(root, &vcs, &plain, &mut records_of, &in_scope, &left_out)?
        {
            return Ok(counts);
        }
    }
    count_change_core(root, reader, scan, &left_out_paths(&vcs, root), |_| Ok(()))
}
