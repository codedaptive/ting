use std::cell::Cell;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use super::cold_hold::cold_hold;
use super::cold_in_memory_fits::cold_in_memory_fits;
use super::cold_peak_bytes::cold_peak_bytes;
use super::cold_reservation_guard::ColdReservationGuard;
use super::detect_framework_names_stamped::detect_framework_names_stamped;
use super::extract_batch_size::extract_batch_size;
use super::finish_index_build::finish_index_build;
use super::index_pool_events::IndexPoolEvents;
use super::index_seams::IndexSeams;
use super::link_extraction::link_extraction;
use super::new_index_result::new_index_result;
use super::not_indexed_pairs::not_indexed_pairs;
use super::now_ms::now_ms;
use super::pick_cold_route::pick_cold_route;
use super::run_frameworks::run_frameworks;
use super::scan_beside::scan_beside;
use super::scan_index_paths::scan_index_paths;
use super::scanned_bytes::scanned_bytes;
use super::summarize_scan_skips::summarize_scan_skips;
use super::with_cancel_mirror::with_cancel_mirror;
use super::write_bundles_for::write_bundles_for;
use super::{
    elapsed_ms, flush_bundles, framework_warnings, frameworks_named, index_state_value, pool_shape,
    run_watched_pool, stamp_index_state, FileBundle, IndexOptions, IndexProgress, IndexResult,
};
use crate::{begin_git_index_state, clear_git_index_state, IndexState, INDEX_STATE_KEY};
use ::extract_base::ExtractCancel;
use ::search::SearchSink;
use ::shared::git::Vcs;
use ::source_files::ScanSkipStats;
use ::store::{Store, StoreError};

#[allow(clippy::too_many_arguments)]
pub(crate) fn index_repo_with<V: Vcs + Sync>(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut (dyn SearchSink + Send),
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
    seams: IndexSeams,
    framework_vcs: &V,
) -> Result<IndexResult, StoreError> {
    let started = Instant::now();
    let phase = Cell::new(None);
    let mut reported = |report: &IndexProgress| {
        phase.set(Some(report.phase));
        progress(report)
    };
    let progress: &mut dyn FnMut(&IndexProgress) = &mut reported;
    let cancelled = || cancel.is_some_and(|flag| flag.load(Ordering::SeqCst));
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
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
    let ((frameworks, markers), recorded) = run_frameworks(
        framework_vcs,
        store,
        root,
        options.commit_tree,
        &paths,
        |view| detect_framework_names_stamped(view, &paths),
        |names| (names, Vec::new()),
    )?;
    let total = paths.len();
    let eligible = fresh && options.resolve && store.supports_cold_resolved_write().unwrap_or(false);
    let available = if fresh { (seams.memory)() } else { 0 };
    let reservations = options.cold_reservations;
    let hold = cold_hold(fresh, total, || scanned_bytes(root, &paths), available, reservations);
    let _reservation = reservations.filter(|_| hold).map(ColdReservationGuard);
    let mut result = new_index_result(total, elapsed_ms(started.elapsed()));
    result.warnings.extend(framework_warnings(recorded));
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
    let mut write = |bundles: &[FileBundle]| write_bundles_for(store, hold, bundles);
    let mut events = IndexPoolEvents {
        root,
        paths: &paths,
        overrides: &scan.overrides,
        budget: &*seams.budget,
        indexed_at,
        per_batch: extract_batch_size(hold, options.files_per_batch),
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
    if !hold {
        flush_bundles(&mut buffer, &mut write, &mut result, &mut written, progress)?;
    }
    result.cancelled = cancelled();
    let route = pick_cold_route(hold, result.cancelled, || {
        eligible && cold_in_memory_fits(cold_peak_bytes(&buffer), (seams.memory)(), reservations)
    });
    let warning = link_extraction(
        store, root, options, fresh, indexed_at, &mut result, progress, search, &phase,
        route, buffer, &mut write, written,
    )?;
    result.warnings.extend(warning);
    if result.success {
        let git = git_state.as_ref().map(|(git, snapshot)| (*git, snapshot));
        let digest = options.scope_digest.as_deref();
        let not_indexed = &not_indexed_pairs(&stats);
        finish_index_build(
            store, root, git, digest, &paths, &frameworks, &markers, recorded, &result, not_indexed, indexed_at,
            options.job_step, options.commit_tree,
        )?;
    } else {
        stamp_index_state(&result, &mut |key, value| {
            let _ = store.set_metadata(key, value, indexed_at);
        });
    }
    result.timings.total_ms = elapsed_ms(started.elapsed());
    Ok(result)
}
