use super::project_id::ProjectId;
use super::ProjectHandle;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

pub(super) struct StatusOpen {
    pub(super) id: ProjectId,
    pub(super) handle: Arc<dyn ProjectHandle>,
    pub(super) stack: Vec<PathBuf>,
    pub(super) stamp: Option<String>,
    pub(super) used_at: Instant,
    pub(super) pinned: bool,
}
