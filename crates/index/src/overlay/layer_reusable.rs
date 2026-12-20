use super::layer_reuse_facts::LayerReuseFacts;
use super::layer_scope_current::layer_scope_current;

pub(crate) fn layer_reusable(facts: &LayerReuseFacts, current_digest: &dyn Fn() -> String) -> bool {
    facts.current
        && facts.pin_current
        && facts.base_settled
        && facts.base_epoch == facts.pinned_epoch
        && facts.stack_complete
        && layer_scope_current(
            facts.dirty_paths_recorded,
            facts.scope_digest.as_deref(),
            current_digest,
        )
}
