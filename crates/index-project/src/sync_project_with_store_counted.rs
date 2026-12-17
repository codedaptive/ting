//! `sync_project_with_store_counted`: `sync_project_with_store`, with the not-indexed counts of a whole-tree walk.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::compact_search::compact_search;
use crate::open_hold_search::open_hold_search;
use crate::settle_search::settle_search;
use crate::project_index_error::ProjectIndexError;
use store_handle::Store;
use index_git::scope_digest;
use index_search::is_sink_warning;
use index_engine::sync_paths_counted;
use watcher_bursts::ChangeSet;
use index_types::IndexOptions;
use index_data::IndexProgress;
use index_search::NoSearchSink;
use search_sink_api::SearchSink;
use index_sync::SyncResult;
use search_writer::SearchWriter;

/// `sync_project_with_store`, which has the full contract, also handing back the not-indexed counts of a whole-tree
/// walk (`sync_paths_counted`): `Some` when the sync walked the whole tree, `None` for named paths (server spec rule
/// 46). A writer opened here whose check warned is discarded and dropped before the sync (`open_checked`), and an
/// open that failed leaves no writer, so either way the sync runs without search; when the discard fails too, its
/// warning follows the check's. The open's or check's warning comes first in the warnings, of the result or of the
/// error when the sync fails.
pub fn sync_project_with_store_counted(
    root: &Path,
    store: &Store,
    search: &mut Option<SearchWriter>,
    changes: &ChangeSet,
    options: &IndexOptions<'_>,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(SyncResult, Option<[(&'static str, String); 3]>), ProjectIndexError> {
    let db_path = store.path();
    let (mut writer, opened) = match search.take() {
        Some(writer) => (Some(writer), Vec::new()),
        None => open_checked(store, db_path),
    };
    let mut no_search = NoSearchSink;
    let sink: &mut dyn SearchSink = match writer.as_mut() {
        Some(writer) => writer,
        None => &mut no_search,
    };
    let owned_whole_tree = changes.full_rescan && !options.job_step;
    let scope_digest = options.git.filter(|_| owned_whole_tree).map(|vcs| scope_digest(vcs, root));
    let options = IndexOptions {
        scope_digest,
        scan: Some(::watcher_scope::project_index::project_scan_config(root, options.scan.as_ref())),
        ..options.clone()
    };
    let synced = sync_paths_counted(root, store, changes, &options, None, sink, progress, cancel);
    let (mut result, not_indexed) = match synced {
        Ok(synced) => synced,
        Err(error) => {
            // Store commits may have succeeded without their sidecar batches; the next open must rebuild.
            let (_, discarded) = settle_search(writer, db_path, true);
            return Err(ProjectIndexError {
                error,
                warnings: opened.into_iter().chain(discarded).collect(),
            });
        }
    };
    result.warnings.splice(0..0, opened);
    if !result
        .warnings
        .iter()
        .any(|warning| is_sink_warning(warning))
    {
        result.warnings.extend(
            writer
                .as_mut()
                .and_then(|writer| compact_search(store, writer)),
        );
    }
    let behind = result
        .warnings
        .iter()
        .any(|warning| is_sink_warning(warning));
    let (kept, discarded) = settle_search(writer, db_path, behind);
    result.warnings.extend(discarded);
    *search = kept;
    Ok((result, not_indexed))
}

/// The writer `open_hold_search` opens, or none when its open or check warned: such a writer is discarded
/// (`settle_search`) and dropped, as `take_hold_search` drops one. The warnings are the check's, then the discard's
/// when the discard failed.
fn open_checked(store: &Store, db_path: &Path) -> (Option<SearchWriter>, Vec<String>) {
    match open_hold_search(store, db_path) {
        (writer, None) => (writer, Vec::new()),
        (writer, Some(warning)) => {
            let (_, discarded) = settle_search(writer, db_path, true);
            (None, std::iter::once(warning).chain(discarded).collect())
        }
    }
}
