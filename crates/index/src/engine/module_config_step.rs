use std::collections::HashSet;

use super::open_synthesis::open_synthesis;
use super::plan_rebind::plan_rebind;
use super::sync_run::SyncRun;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::resolve_base::module_config::{
    changed_module_configs, module_config_languages, module_config_snapshot, MODULE_CONFIG_METADATA_KEY,
};
use ::resolve_base::store_context::StoreContext;
use ::store::StoreError;

pub(super) fn module_config_step(
    run: &SyncRun,
    pending: &mut bool,
    before_write: &mut dyn FnMut() -> Result<(), StoreError>,
) -> Result<(bool, Option<String>), StoreError> {
    if !run.options.resolve {
        return Ok((false, None));
    }
    let stored = run.store.metadata(MODULE_CONFIG_METADATA_KEY)?;
    let now = module_config_snapshot(&StoreContext::new(run.store, run.root), stored.as_deref());
    let changed = changed_module_configs(stored.as_deref(), &now);
    if !changed.is_empty() {
        if run.cancelled() {
            return Ok((true, None));
        }
        open_synthesis(pending, || Ok(true), || run.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at))?;
        before_write()?;
        for language in module_config_languages(&changed) {
            if run.cancelled() {
                return Ok((true, None));
            }
            let (ids, references) =
                plan_rebind(run.store.resolution_edges_by_source_language(language)?, &HashSet::new());
            if !references.is_empty()
                && run.store.replace_edges_with_references_with_stop(&ids, &references, run.cancel)?.stopped
            {
                return Ok((true, None));
            }
            if run.cancelled()
                || run.store.requeue_parked_references_by_language_with_stop(language, None, run.cancel)?.stopped
            {
                return Ok((true, None));
            }
        }
        run.store.set_metadata(MODULE_CONFIG_METADATA_KEY, &now, run.indexed_at)?;
    }
    Ok((!changed.is_empty(), Some(now)))
}
