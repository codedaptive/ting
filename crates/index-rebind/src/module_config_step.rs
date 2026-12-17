//! `module_config_step`: reopen the languages whose module-config files changed since the index was stamped.

use std::collections::HashSet;

use index_sync::open_synthesis;
use crate::plan_rebind::plan_rebind;
use index_sync::SyncRun;
use ::resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::resolve_base_snapshot::{
    changed_module_configs, module_config_languages, module_config_snapshot, MODULE_CONFIG_METADATA_KEY,
};
use resolve_base_model::context::ResolutionContext;
use graph_data::GraphError;

/// The fork's module-config check on every sync (fork `4fdda779`, `src/index.ts`:1324-1345): the snapshot of the
/// config files resolution reads (`module_config_snapshot`, keeping the stored snapshot's keys) is compared with the
/// one stored under `MODULE_CONFIG_METADATA_KEY` (`changed_module_configs`; none stored compares as nothing changed).
/// On a change, synthesis is marked pending (`open_synthesis`, unconditionally as the fork does), `before_write` is
/// called before the first reopen write (the sync's incomplete mark, `JobMark::mark`), and for each
/// language the changed files govern (`module_config_languages`) every resolution edge from that language's nodes
/// is turned back into its pending reference (`plan_rebind` with no file skipped, then
/// `replace_edges_with_references`) and its parked references are requeued: the fork's
/// `resurrectResolutionEdgesForLanguage` (`src/extraction/index.ts`:3688-3703). An unstamped edge stays, as there.
/// The sync's sweep resolves what this reopened. The snapshot is not written here: a successful sync stamps it in its
/// finish, after the sweep (`finish_sync`, `module_config_stamp_step`), so a sync stopped before then leaves the stored
/// snapshot as it was and the next sync sees the same change and reopens again (server spec rule 56).
/// With resolution off (`IndexOptions::resolve`) it does nothing, a Tessera choice: the fork's sync always resolves,
/// and reopening here would spend the change before any sync resolves it.
/// Returns whether a config changed; a store error while reading or reopening, or from `before_write`, is returned.
/// Construct the context only after the metadata read succeeds and resolution is enabled.
pub fn module_config_step<C: ResolutionContext>(
    context: impl FnOnce() -> C,
    run: &SyncRun<'_, impl graph_api::ProjectGraph + graph_api::IndexWrite>,
    edges: &crate::RebindEdges,
    pending: &mut bool,
    before_write: &mut dyn FnMut() -> Result<(), GraphError>,
) -> Result<bool, GraphError> {
    if !run.options.resolve {
        return Ok(false);
    }
    let stored = run.store.metadata(MODULE_CONFIG_METADATA_KEY)?;
    let now = module_config_snapshot(&context(), stored.as_deref());
    let changed = changed_module_configs(stored.as_deref(), &now);
    if !changed.is_empty() {
        open_synthesis(pending, || Ok(true), || run.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at))?;
        before_write()?;
        for language in module_config_languages(&changed) {
            let (ids, references) =
                plan_rebind((edges.by_language)(language)?, &HashSet::new());
            if !references.is_empty() {
                (edges.replace)(&ids, &references)?;
            }
            run.store.requeue_parked_references_by_language(language, None)?;
        }
    }
    Ok(!changed.is_empty())
}
