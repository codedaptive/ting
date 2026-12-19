use super::layer_reuse_facts::LayerReuseFacts;
use super::layer_scope_current::layer_scope_current;

pub(crate) fn layer_reusable(facts: &LayerReuseFacts) -> bool {
    !facts.build_mark
        && facts.own_complete
        && facts.pin_current
        && facts.base_settled
        && facts.stack_complete
        && facts.own_commit_recorded
        && !facts.folding
        && layer_scope_current(
            facts.dirty_paths_recorded,
            facts.scope_digest.as_deref(),
            &facts.current_scope_digest,
        )
}
