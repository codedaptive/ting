pub(crate) struct LayerReuseFacts {
    pub(crate) build_mark: bool,
    pub(crate) own_complete: bool,
    pub(crate) pin_current: bool,
    pub(crate) base_settled: bool,
    pub(crate) stack_complete: bool,
    pub(crate) own_commit_recorded: bool,
    pub(crate) folding: bool,
    pub(crate) dirty_paths_recorded: bool,
    pub(crate) scope_digest: Option<String>,
    pub(crate) current_scope_digest: String,
}
