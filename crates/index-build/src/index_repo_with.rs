//! `index_repo_with`: `index_repo` with its extraction, budget and clock given.

use std::cell::Cell;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use index_extract::IndexPoolEvents;
use crate::index_seams::IndexSeams;
use crate::rebuild_search_beside::rebuild_search_beside;
use crate::scan_index_paths::scan_index_paths;
use extract_base_context::ExtractCancel;
use search_sink_api::SearchSink;
use ::source_data::ScanSkipStats;
use store_handle::Store;
use ::store_kit::StoreError;
use index_extract::flush_bundles;
use index_extract::{write_bundles, FileBundle};
use index_frameworks::detect_framework_names_stamped;
use index_frameworks::frameworks_named;
use index_git::begin_git_index_state;
use index_git::clear_git_index_state;
use crate::link::link;
use index_stamps::finish_index_build;
use index_stamps::not_indexed_pairs;
use index_stamps::stamp_index_state;
use index_stamps::summarize_scan_skips;
use index_status::index_state_value;
use index_status::{IndexState, INDEX_STATE_KEY};
use index_time::elapsed_ms;
use index_time::epoch_ms;
use index_types::pool_shape;
use index_types::with_cancel_mirror;
use index_types::{IndexOptions, IndexResult};
use index_data::IndexProgress;
use index_workers::run_watched_pool;

/// Run the cold build with the supplied extraction function, budget and clock.
pub fn index_repo_with(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut (dyn SearchSink + Send),
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
    seams: IndexSeams,
) -> Result<IndexResult, StoreError> {
    let started = Instant::now();
    // Every report goes through here, so the phase last shown is known when the sidecar rebuild pulses at its join.
    let phase = Cell::new(None);
    let mut reported = |report: &IndexProgress| {
        phase.set(Some(report.phase));
        progress(report)
    };
    let progress: &mut dyn FnMut(&IndexProgress) = &mut reported;
    let cancelled = || cancel.is_some_and(|flag| flag.load(Ordering::SeqCst));
    let indexed_at = options.indexed_at.unwrap_or_else(|| epoch_ms(std::time::SystemTime::now()));
    // Fresh as the fork's `freshDb` (:681); a failed read, where the fork throws, counts as not fresh here.
    let fresh = store.counts().is_ok_and(|counts| counts.nodes == 0);
    // The cold build runs under its caller's incomplete mark, so a stored commit is cleared at once.
    let git_state = match options.git {
        Some(git) => {
            let snapshot = begin_git_index_state(store, git, root, true, false, indexed_at)?;
            if snapshot.clear {
                clear_git_index_state(store, indexed_at)?;
            }
            Some((git, snapshot))
        }
        None => None,
    };
    // Marked in flight before the extraction writes, so a run killed mid-way leaves "indexing" behind; advisory, so a
    // failed write is dropped (fork `src/index.ts`:709-713). A fresh store starts its vocabulary empty (:715-722).
    let _ = store.set_metadata(INDEX_STATE_KEY, index_state_value(IndexState::Indexing), indexed_at);
    let _ = fresh.then(|| store.clear_name_segment_vocab());
    let scan = options.scan.clone().unwrap_or_default();
    let mut stats = ScanSkipStats::default();
    let mut paths = scan_index_paths(root, &scan, progress, &mut stats);
    paths.sort();
    let (frameworks, markers) = detect_framework_names_stamped(root, &paths);
    let total = paths.len();
    let mut result = index_data::IndexResult::new(total, elapsed_ms(started.elapsed()));
    // Omit the fork's discovery summary if cancellation is already requested; this snapshot controls metadata
    // only, not stopping: the pool still hands over its first file, if any, before checking cancellation.
    if !cancelled() {
        (result.files_skipped_unsupported, result.top_unsupported_extensions) = summarize_scan_skips(&stats);
    }
    let (threads, window) = pool_shape(options);
    let paths = Arc::new(paths);
    let token = ExtractCancel::new();
    let work = Arc::new({
        let (root, paths, overrides) = (root.to_path_buf(), Arc::clone(&paths), scan.overrides.clone());
        let (extract, token, frameworks) = (Arc::clone(&seams.extract), token.clone(), frameworks.clone());
        move |i: usize| {
            let began = Instant::now();
            let bundle = extract(&root, &paths[i], &overrides, indexed_at, &frameworks_named(&frameworks), &token);
            (bundle, began.elapsed())
        }
    });
    let mut write = |bundles: &[FileBundle]| write_bundles(store, bundles);
    let mut events = IndexPoolEvents {
        sources: &source_files::DiskSource,
        root,
        paths: &paths,
        overrides: &scan.overrides,
        budget: &*seams.budget,
        indexed_at,
        per_batch: options.files_per_batch.max(1),
        result: &mut result,
        buffer: Vec::new(),
        written: 0,
        failure: None,
        write: &mut write,
        progress: &mut *progress,
        cancelled: &cancelled,
        handed: 0,
    };
    with_cancel_mirror(cancel, &token, || run_watched_pool(total, threads, window, work, seams.clock, &mut events));
    let IndexPoolEvents { mut buffer, mut written, failure, .. } = events;
    if let Some(err) = failure {
        return Err(err.into());
    }
    flush_bundles(&mut buffer, &mut write, &mut result, &mut written, progress)?;
    result.cancelled = cancelled();
    // The sidecar rebuild runs beside resolution, synthesis and the prune, on a scoped thread from nodes read first;
    // at the join it pulses progress from the sidecar's progress, and it is stamped before the finish, so no reader
    // sees a finished index whose search index is not yet built (server spec rule 56).
    let ((), warning) = rebuild_search_beside(store, search, progress, &phase, |progress| {
        link(store, root, options, fresh, indexed_at, &mut result, progress)
    });
    result.warnings.extend(warning);
    if result.success {
        let git = git_state.as_ref().map(|(git, snapshot)| (*git, snapshot));
        let digest = options.scope_digest.as_deref();
        let not_indexed = &not_indexed_pairs(&stats);
        finish_index_build(store, root, git, digest, &paths, &frameworks, &markers, &result, not_indexed,
            |metadata, removed| store.finish_index_job_removing(&graph_data::StoreBatch::default(), metadata, removed, indexed_at).map(|_| ()))?;
    } else {
        // Advisory like the fork's end-of-index reconcile (`src/index.ts`:915-944), so a failed write is dropped.
        stamp_index_state(&result, &mut |key, value| {
            let _ = store.set_metadata(key, value, indexed_at);
        });
    }
    result.timings.total_ms = elapsed_ms(started.elapsed());
    Ok(result)
}
