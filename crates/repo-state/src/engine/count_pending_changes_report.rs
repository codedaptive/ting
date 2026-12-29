use std::cell::{Cell, LazyCell};

use super::count_held::count_held;
use std::path::Path;

use super::count_change_core::count_change_core;
use super::head_at_recorded::head_at_recorded;
use super::{
    count_layer_changes, count_plain_changes, count_recorded_changes, held_in_folder,
    read_settled_scope, route_pending_counts, with_sparse_view, PendingChangeCounts,
    PendingChangeReport, ScopeVerdict, SparseNotRead,
};
use ::shared::git::default_vcs;
use ::source_files::{build_scope_ignore, is_source_file_with, ScanConfig};
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::StoreError;

pub fn count_pending_changes_report(
    root: &Path,
    reader: &::store::Store,
    scan: &ScanConfig,
    watched: Option<&[String]>,
) -> Result<PendingChangeReport, StoreError> {
    let vcs = default_vcs();
    let scope = LazyCell::new(|| build_scope_ignore(root, scan, None));
    let sparse_unread = Cell::new(false);
    let counts = with_sparse_view(&vcs, root, |files, folder| {
        let held = count_held(held_in_folder(&vcs, root), &sparse_unread);
        let in_scope = |path: &str| {
            let overrides = Some(&scan.overrides);
            is_source_file_with(files, path, overrides, Some(folder))
                && ScopeVerdict::of(files, path, folder, overrides, &scope) == ScopeVerdict::InScope
        };
        let records_of = || |paths: &[&str]| reader.files_by_paths(paths);
        route_pending_counts(
            read_settled_scope(reader, &vcs, root, scan)?,
            watched,
            || {
                let recorded = reader.own_metadata(INDEXED_AT_COMMIT_KEY)?;
                Ok(head_at_recorded(&vcs, root, recorded.as_deref()))
            },
            |paths| count_recorded_changes(root, paths, &mut records_of(), &in_scope, &held),
            |layer| count_layer_changes(root, &vcs, layer, &mut records_of(), &in_scope, &held),
            |plain| count_plain_changes(root, &vcs, plain, &mut records_of(), &in_scope, &held),
            || count_change_core(root, reader, scan, &held, |_| Ok(())),
        )
    });
    match counts {
        Ok(counts) => Ok(PendingChangeReport { counts: counts?, sparse_unread: sparse_unread.get() }),
        Err(SparseNotRead) => Ok(PendingChangeReport {
            counts: PendingChangeCounts::default(),
            sparse_unread: true,
        }),
    }
}
