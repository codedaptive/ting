use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::{files_per_batch_or_cold, settle_search, ProjectIndexError};
use ::store::Store;
use crate::engine::scope_digest;
use crate::index::{index_repo_seamed, IndexSeams};
use crate::is_sink_warning;
use crate::sink_warning;
use crate::IndexOptions;
use crate::IndexProgress;
use crate::IndexResult;
use crate::NoSearchSink;
use ::search::SearchSink;
use ::search::search::corpus::SearchWriter;

pub(crate) fn build_project_index_seamed(
    root: &Path,
    db_path: &Path,
    options: &IndexOptions<'_>,
    store_busy_timeout: Duration,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
    seams: IndexSeams,
) -> Result<IndexResult, ProjectIndexError> {
    let store =
        Store::open_writer_with_busy_timeout(db_path, store_busy_timeout).map_err(|error| {
            ProjectIndexError {
                error,
                warnings: Vec::new(),
            }
        })?;
    let (mut search, opened) = match SearchWriter::open(db_path) {
        Ok(writer) => (Some(writer), None),
        Err(err) => (None, Some(sink_warning("open", &err))),
    };
    let mut no_search = NoSearchSink;
    let sink: &mut (dyn SearchSink + Send) = match search.as_mut() {
        Some(writer) => writer,
        None => &mut no_search,
    };
    let scope_digest = options.git.map(|vcs| scope_digest(vcs, root));
    let options = IndexOptions {
        scope_digest,
        scan: Some(::watcher::project_index::project_scan_config(root, options.scan.as_ref())),
        files_per_batch: files_per_batch_or_cold(options.files_per_batch),
        ..options.clone()
    };
    let indexed =
        store.with_cold_build(|store| index_repo_seamed(root, store, &options, sink, progress, cancel, seams));
    let closed = store.close();
    let mut result = match indexed {
        Ok(result) => result,
        Err(error) => {
            let (_, discarded) = settle_search(search, db_path, true);
            return Err(ProjectIndexError {
                error,
                warnings: discarded.into_iter().collect(),
            });
        }
    };
    result.warnings.splice(0..0, opened);
    let behind = result
        .warnings
        .iter()
        .any(|warning| is_sink_warning(warning));
    let (_, discarded) = settle_search(search, db_path, behind);
    result.warnings.extend(discarded);
    closed.map(|()| result).map_err(|error| ProjectIndexError {
        error,
        warnings: Vec::new(),
    })
}
