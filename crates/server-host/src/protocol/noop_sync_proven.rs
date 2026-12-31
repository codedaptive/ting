use super::noop_sync_facts::NoopSyncFacts;
use ::repo_state::PendingChangeCounts;
use ::server_core::protocol::QueuePlace;
use ::store::IndexCompletion;

pub(super) fn noop_sync_proven(facts: &NoopSyncFacts) -> bool {
    facts.completion == Some(IndexCompletion::Complete)
        && facts.job == Some(QueuePlace::NotQueued)
        && !facts.layer
        && facts.copied_in == Some(false)
        && facts.changes == Some(PendingChangeCounts::default())
        && facts.recorded_module_config.is_some()
        && facts.module_config_now == facts.recorded_module_config
        && metadata_unchanged(facts)
}

fn metadata_unchanged(facts: &NoopSyncFacts) -> bool {
    let Some(head) = facts.head.as_deref().map(str::trim).filter(|head| !head.is_empty()) else {
        return false;
    };
    let scope = facts.recorded_scope.as_deref().map(str::trim).unwrap_or_default();
    facts.recorded_commit.as_deref().map(str::trim) == Some(head)
        && !scope.is_empty()
        && facts.scope_now.as_deref() == Some(scope)
        && facts.dirty_now.as_ref().is_some_and(Vec::is_empty)
        && facts.checkpoint.as_ref().is_some_and(Vec::is_empty)
}
