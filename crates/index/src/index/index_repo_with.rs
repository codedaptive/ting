//! `index_repo_with`: `index_repo` with its extraction, budget and clock given.

use std::cell::Cell;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use super::cold_search_nodes::cold_search_nodes;
use super::detect_framework_names_stamped::detect_framework_names_stamped;
use super::elapsed_ms::elapsed_ms;
use super::extract_batch_size::extract_batch_size;
use super::flush_bundles::flush_bundles;
use super::index_pool_events::IndexPoolEvents;
use super::index_seams::IndexSeams;
use super::link_after_write::link_after_write;
use super::link_and_prune::link_and_prune;
use super::new_index_result::new_index_result;
use super::not_indexed_pairs::not_indexed_pairs;
use super::now_ms::now_ms;
use super::pool_shape::pool_shape;
use super::rebuild_search_beside::rebuild_search_beside;
use super::rebuild_search_beside_nodes::rebuild_search_beside_nodes;
use super::scan_beside::scan_beside;
use super::scan_index_paths::scan_index_paths;
use super::finish_index_build::finish_index_build;
use super::summarize_scan_skips::summarize_scan_skips;
use super::with_cancel_mirror::with_cancel_mirror;
use super::write_bundles_for::write_bundles_for;
use super::{
    frameworks_named, index_state_value, run_watched_pool, stamp_index_state, FileBundle, IndexOptions,
    IndexProgress, IndexResult,
};
use crate::{IndexState, INDEX_STATE_KEY};
use ::extract_base::ExtractCancel;
use ::source_files::ScanSkipStats;
use ::store::Store;
use ::store::StoreError;
use crate::begin_git_index_state;
use crate::clear_git_index_state;
use ::search::SearchSink;

pub(crate) fn index_repo_with(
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
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    // Fresh as the fork's `freshDb` (:681); a failed read, where the fork throws, counts as not fresh here.
    let fresh = store.counts().is_ok_and(|counts| counts.nodes == 0);
    let scan = options.scan.clone().unwrap_or_default();
    let mut stats = ScanSkipStats::default();
    let (mut paths, git_state) = scan_beside(
        |report| scan_index_paths(root, &scan, report, &mut stats),
        || {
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
            let _ = store.set_metadata(INDEX_STATE_KEY, index_state_value(IndexState::Indexing), indexed_at);
            let _ = fresh.then(|| store.clear_name_segment_vocab());
            Ok::<_, StoreError>(git_state)
        },
        progress,
    );
    let git_state = git_state?;
    paths.sort();
    let (frameworks, markers) = detect_framework_names_stamped(root, &paths);
    let total = paths.len();
    let mut result = new_index_result(total, elapsed_ms(started.elapsed()));
    // Omit the fork's discovery summary if cancellation is already requested; this snapshot controls metadata
    // only, not stopping: the pool still hands over its first file, if any, before checking cancellation.
    if !cancelled() {
        (result.files_skipped_unsupported, result.top_unsupported_extensions) =
            summarize_scan_skips(&stats);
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
    let mut write = |bundles: &[FileBundle]| write_bundles_for(store, fresh, bundles);
    let mut events = IndexPoolEvents {
        root,
        paths: &paths,
        overrides: &scan.overrides,
        budget: &*seams.budget,
        indexed_at,
        per_batch: extract_batch_size(fresh, options.files_per_batch),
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
        return Err(err);
    }
    let warning = if fresh {
        result.cancelled = cancelled();
        let nodes = cold_search_nodes(&buffer);
        let mut write_first = |result: &mut IndexResult, progress: &mut dyn FnMut(&IndexProgress)| {
            flush_bundles(&mut buffer, &mut write, result, &mut written, progress)
        };
        let (linked, warning) = rebuild_search_beside_nodes(store, search, nodes, progress, &phase, |progress| {
            link_after_write(store, root, options, fresh, indexed_at, &mut result, progress, &mut write_first)
        });
        linked?;
        warning
    } else {
        flush_bundles(&mut buffer, &mut write, &mut result, &mut written, progress)?;
        result.cancelled = cancelled();
        let ((), warning) = rebuild_search_beside(store, search, progress, &phase, |progress| {
            link_and_prune(store, root, options, fresh, indexed_at, &mut result, progress)
        });
        warning
    };
    result.warnings.extend(warning);
    if result.success {
        let git = git_state.as_ref().map(|(git, snapshot)| (*git, snapshot));
        let digest = options.scope_digest.as_deref();
        let not_indexed = &not_indexed_pairs(&stats);
        finish_index_build(store, root, git, digest, &paths, &frameworks, &markers, &result, not_indexed, indexed_at)?;
    } else {
        // Advisory like the fork's end-of-index reconcile (`src/index.ts`:915-944), so a failed write is dropped.
        stamp_index_state(&result, &mut |key, value| {
            let _ = store.set_metadata(key, value, indexed_at);
        });
    }
    result.timings.total_ms = elapsed_ms(started.elapsed());
    Ok(result)
}
