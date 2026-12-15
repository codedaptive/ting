//! `run_sync`: reconcile a sync's candidates and bring the store and the search sidecar in step, then finish.

use std::collections::HashSet;

use crate::finish_sync::finish_sync;
use index_status::follow_sync_frameworks;
use crate::job_mark::JobMark;
use crate::sync_framework_names::sync_framework_names;
use crate::sync_scope::SyncScope;
use ::resolve_synthesis::refresh_synthesis;
use ::resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::resolve_base_store::StoreContext;
use search_sink_api::SearchSink;
use ::store_kit::StoreError;
use store_schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
use index_changes::{reconcile, refresh_stats};
use index_git::begin_git_index_state;
use index_rebind::{
    definition_delta, definition_pairs, delta_opens_synthesis, module_config_step, rebind_step, refresh_step,
    sweep_step,
};
use index_replacement::{reextract, remove_files};
use index_resolution::resolve_scoped_step;
use resolve_store_parallel::{resolve_store_references_parallel, store_writer};
use index_search::{notify_search, rebuild_search};
use index_sync::SyncResult;
use index_sync::{open_synthesis, sync_synthesis_due, SyncRun};
use index_time::elapsed_ms;
use index_types::{pool_shape, ResolutionOutcome};
use index_data::{IndexPhase, IndexProgress};

/// Why a sync that wrote, removed and reopened nothing did not resolve. References still pending from an earlier run
/// that did not resolve (turned off, cancelled or failed) are tried by the next sync that resolves.
const NOTHING_CHANGED: &str = "nothing changed: no file was written or removed and no module config moved";

/// Apply one reconciliation plan, publish the search changes and finish a successful job.
pub(super) fn run_sync(
    run: &SyncRun<'_, store_handle::Store>,
    scope: SyncScope,
    mut mark: JobMark<'_>,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<SyncResult, StoreError> {
    progress(&IndexProgress { phase: IndexPhase::Scanning, current: 0, total: 0, current_file: None });
    let mut pending = false;
    open_synthesis(
        &mut pending,
        || sync_synthesis_due(run.store, run.store.metadata(LAYER_KIND_KEY)?.as_deref() == Some(LAYER_KIND_OVERLAY)),
        || Ok(run.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at)?),
    )?;
    let git_state = match run.options.git {
        Some(git) => {
            Some((git, begin_git_index_state(run.store, git, run.root, scope.full, mark.resumes(), run.indexed_at)?))
        }
        None => None,
    };
    let (threads, window) = pool_shape(run.options);
    let plan = reconcile(&source_files::DiskSource, run.root, &scope.candidates, threads, window);
    if !run.cancelled() {
        mark.mark(!plan.restat.is_empty())?;
        refresh_stats(run.store, &plan.restat)?;
    }
    let changed: Vec<String> = plan.added.iter().chain(&plan.modified).cloned().collect();
    let mut result = SyncResult {
        success: false,
        cancelled: false,
        files_checked: scope.files_checked,
        added: plan.added,
        modified: plan.modified,
        removed: Vec::new(),
        unchanged: plan.unchanged,
        failed: plan.unreadable.iter().map(|(path, _)| path.clone()).collect(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: index_data::IndexResult::new(changed.len(), elapsed_ms(run.started.elapsed())),
        warnings: plan.unreadable.iter().map(|(path, err)| format!("could not read {path}: {err}")).collect(),
    };
    let rewritten: HashSet<String> = changed.iter().chain(&plan.removed).cloned().collect();
    let sampled: Vec<String> = rewritten.iter().cloned().collect();
    let before = definition_pairs(run.store, &sampled)?;
    mark.mark(!plan.removed.is_empty())?;
    remove_files(run, plan.removed, &rewritten, &mut result, &mut pending)?;
    let frameworks = sync_framework_names(run, scope.scanned, &result.added, !changed.is_empty())?;
    let written = if run.cancelled() {
        Vec::new()
    } else {
        mark.mark(!changed.is_empty())?;
        let names = frameworks.as_deref().unwrap_or_default();
        let scan = run.options.scan.clone().unwrap_or_default();
        let (root, at) = (run.root, run.indexed_at);
        reextract(run, &changed, &rewritten, &mut result, progress, |path, token| {
            let resolvers = index_frameworks::frameworks_named(names);
            index_extract::extract_one(&source_files::DiskSource, root, path, &scan.overrides, at,
                |path, text, language| resolve_frameworks::extract_frameworks(path, text, language, &resolvers),
                |path, text, language| extract_language::extract_language_source_with(path, text, language, token))
        }, &mut pending)?
    };
    follow_sync_frameworks(run.store, frameworks.as_deref(), run.indexed_at); // fork `src/index.ts`:1250
    let delta = definition_delta(&before, &definition_pairs(run.store, &sampled)?);
    open_synthesis(
        &mut pending,
        || delta_opens_synthesis(run.store, &changed, &delta),
        || Ok(run.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at)?),
    )?;
    result.cancelled = run.cancelled();
    result.extraction.cancelled = result.cancelled;
    let edges = index_rebind::RebindEdges {
        by_language: &|language| Ok(run.store.resolution_edges_by_source_language(language)?),
        by_name: &|names, limit, max| Ok(run.store.resolution_edges_by_target_name(names, limit, max)?),
        replace: &|ids, refs| Ok(run.store.replace_edges_with_references(ids, refs)?),
    };
    let configs_still = !result.cancelled
        && !module_config_step(|| StoreContext::new(run.store, run.root), run, &edges, &mut pending, &mut || Ok(mark.mark(true)?))?;
    result.extraction.resolution = if configs_still && written.is_empty() && result.removed.is_empty() {
        ResolutionOutcome::NotRun { reason: NOTHING_CHANGED.into() }
    } else {
        resolve_scoped_step(run.store, store_writer, resolve_store_references_parallel,
            run.root, run.options, &mut result.extraction, progress, Some(&changed))
    };
    let fresh: HashSet<String> = changed.into_iter().collect();
    rebind_step(run, &edges, &delta, &fresh, &result.extraction, &mut pending)?;
    sweep_step(run.store, &mut result.extraction, progress, |result, progress| {
        resolve_scoped_step(run.store, store_writer, resolve_store_references_parallel,
            run.root, run.options, result, progress, None)
    });
    refresh_step(result.cancelled, &result.extraction.resolution, || {
        refresh_synthesis(run.store, &StoreContext::new(run.store, run.root), run.indexed_at).map_err(Into::into)
    })?;
    result.success = !result.cancelled && !matches!(result.extraction.resolution, ResolutionOutcome::Failed { .. });
    result.extraction.success = result.success;
    result.failed.sort();
    // A Tessera decision: the fork's :1866 repairs after any full reconcile, but Tessera's sync can be cancelled or
    // fail resolution and still return, so only a successful one finishes (fork :1863-1865, "a successful recovery").
    let git = git_state.as_ref().map(|(git, snapshot)| (*git, snapshot));
    let owed = git.is_some_and(|(_, snapshot)| snapshot.clear);
    let stamp_due = result.success && mark.is_set();
    result.warnings.extend(if mark.resumes() && result.success {
        rebuild_search(run.store, search)
    } else {
        notify_search(run.store, search, &written, &result.removed, stamp_due)
    });
    finish_sync(run, scope.full, git, &result, mark.is_set(), owed, scope.not_indexed.as_ref())?;
    result.extraction.timings.total_ms = elapsed_ms(run.started.elapsed());
    Ok(result)
}
