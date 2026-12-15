//! `build_project_index`: a one-shot cold build with a store and search sidecar.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crate::settle_search::settle_search;
use crate::project_index_error::ProjectIndexError;
use crate::cold_build_files_per_batch::COLD_BUILD_FILES_PER_BATCH;
use store_handle::Store;
use index_git::scope_digest;
use index_build::index_repo;
use index_search::is_sink_warning;
use index_search::sink_warning;
use index_types::IndexOptions;
use index_data::IndexProgress;
use index_types::IndexResult;
use index_search::NoSearchSink;
use search_sink_api::SearchSink;
use search_writer::SearchWriter;

/// Builds into a fresh project index, returning the engine's result and sidecar warnings. The caller selects
/// `db_path` once through `database_path` (or `database_path_in` for an index kept in a named folder, with
/// `options.scan`'s `index_folder` set to that folder so the walk skips it) and uses that same database file for `discard_project_index` first:
/// this operation does not clear existing rows or select a location. Search follows `db_path`; `root` remains
/// the project scan root, independent of the database's parent. The caller owns `rebuild.pid` and writer locks;
/// this function neither takes nor releases them.
///
/// `options` controls extraction, resolution and transaction size. A `files_per_batch` of 0 (as in
/// `IndexOptions::default()`) means `COLD_BUILD_FILES_PER_BATCH` here; an explicit value is kept. An absent scan
/// override loads `root`'s config once for this build; an explicit scan replaces it, even when empty. With
/// `options.git`, the scope digest (`scope_digest`) is read before that config and recorded by the build's finish.
/// Progress and cancellation are forwarded unchanged. The engine runs inside the store's cold-build bracket
/// (`Store::with_cold_build`): the WAL auto-checkpoint bound is raised for the build, until a failed commit replaces
/// the writer's connection, and a TRUNCATE checkpoint runs when the build ends, also on an engine error or panic;
/// that checkpoint stops short while another connection holds a read snapshot. The writer uses
/// `store_busy_timeout` and is closed after the bracket, on every engine outcome that returns; an engine panic
/// resumes after the bracket closes and unwinds past `close`, dropping the store.
/// A search failure degrades to warnings, not a failed build; discarding a lagging sidecar is attempted, with a
/// warning on failure. Cancellation alone is not lag.
/// An engine error takes precedence over a close error, with failed-discard diagnostics in the returned error.
pub fn build_project_index(
    root: &Path,
    db_path: &Path,
    options: &IndexOptions<'_>,
    store_busy_timeout: Duration,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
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
    // The scope digest is read before the scan config, so a scope edit between the two reads as a change next time.
    let scope_digest = options.git.map(|vcs| scope_digest(vcs, root));
    let options = IndexOptions {
        scope_digest,
        scan: Some(::watcher_scope::project_index::project_scan_config(root, options.scan.as_ref())),
        files_per_batch: match options.files_per_batch {
            0 => COLD_BUILD_FILES_PER_BATCH,
            explicit => explicit,
        },
        ..options.clone()
    };
    let indexed =
        store.with_cold_build(|store| index_repo(root, store, &options, sink, progress, cancel));
    // Close after the cold-build bracket and before settlement; still settle when either operation failed.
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
