use std::cell::LazyCell;
use std::collections::HashSet;
use std::path::Path;

use super::count_whole_tree::count_whole_tree;
use super::head_at_recorded::head_at_recorded;
use super::{
    count_layer_changes, count_plain_changes, count_recorded_changes, left_out_paths,
    read_settled_scope, route_pending_counts, PendingChangeCounts, ScopeVerdict,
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
    let records_of = || |paths: &[&str]| reader.files_by_paths(paths);
    route_pending_counts(
        read_settled_scope(reader, &vcs, root, scan)?,
        watched,
        || {
            let recorded = reader.own_metadata(INDEXED_AT_COMMIT_KEY)?;
            Ok(head_at_recorded(&vcs, root, recorded.as_deref()))
        },
        |paths| count_recorded_changes(root, paths, &mut records_of(), &in_scope, &left_out),
        |layer| count_layer_changes(root, &vcs, layer, &mut records_of(), &in_scope, &left_out),
        |plain| count_plain_changes(root, &vcs, plain, &mut records_of(), &in_scope, &left_out),
        || {
            Ok(count_whole_tree(
                root,
                reader.all_files()?,
                scan,
                &left_out_paths(&vcs, root),
                std::thread::available_parallelism().map_or(1, |n| n.get()),
            ))
        },
    )
}
