use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::{compact_search, open_hold_search, settle_search, ProjectIndexError};
use ::source_files::ScopeIgnore;
use ::store::Store;
use crate::engine::scope_digest;
use crate::is_sink_warning;
use crate::engine::sync_paths_counted;
use ::watcher::ChangeSet;
use crate::IndexOptions;
use crate::IndexProgress;
use crate::NoSearchSink;
use ::search::SearchSink;
use crate::SyncResult;
use ::search::search::corpus::SearchWriter;

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_project_with_store_counted(
    root: &Path,
    store: &Store,
    search: &mut Option<SearchWriter>,
    changes: &ChangeSet,
    options: &IndexOptions<'_>,
    scope: Option<&ScopeIgnore>,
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
        scan: Some(::watcher::project_index::project_scan_config(root, options.scan.as_ref())),
        ..options.clone()
    };
    let synced = sync_paths_counted(root, store, changes, &options, scope, sink, progress, cancel);
    let (mut result, not_indexed) = match synced {
        Ok(synced) => synced,
        Err(error) => {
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

fn open_checked(store: &Store, db_path: &Path) -> (Option<SearchWriter>, Vec<String>) {
    match open_hold_search(store, db_path) {
        (writer, None) => (writer, Vec::new()),
        (writer, Some(warning)) => {
            let (_, discarded) = settle_search(writer, db_path, true);
            (None, std::iter::once(warning).chain(discarded).collect())
        }
    }
}
