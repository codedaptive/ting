pub(crate) struct LayerReuseFacts {
    pub(crate) current: bool,
    pub(crate) pin_current: bool,
    pub(crate) base_settled: bool,
    pub(crate) base_epoch: Option<String>,
    pub(crate) pinned_epoch: Option<String>,
    pub(crate) stack_complete: bool,
    pub(crate) dirty_paths_recorded: bool,
    pub(crate) scope_digest: Option<String>,
}
