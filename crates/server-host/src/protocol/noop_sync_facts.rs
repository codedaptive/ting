use ::repo_state::PendingChangeCounts;
use ::server_core::protocol::QueuePlace;
use ::store::IndexCompletion;

#[derive(Default)]
pub(super) struct NoopSyncFacts {
    pub(super) completion: Option<IndexCompletion>,
    pub(super) job: Option<QueuePlace>,
    pub(super) layer: bool,
    pub(super) head: Option<String>,
    pub(super) recorded_commit: Option<String>,
    pub(super) checkpoint: Option<Vec<String>>,
    pub(super) dirty_now: Option<Vec<String>>,
    pub(super) scope_now: Option<String>,
    pub(super) recorded_scope: Option<String>,
    pub(super) copied_in: Option<bool>,
    pub(super) changes: Option<PendingChangeCounts>,
    pub(super) recorded_module_config: Option<String>,
    pub(super) module_config_now: Option<String>,
}
