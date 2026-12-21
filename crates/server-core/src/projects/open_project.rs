use super::ProjectHandle;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

pub(super) struct OpenProject {
    pub(super) root: PathBuf,
    pub(super) folder: Option<String>,
    pub(super) stack: Vec<PathBuf>,
    pub(super) stamp: Option<String>,
    pub(super) handle: Arc<dyn ProjectHandle>,
    pub(super) used_at: Instant,
    pub(super) pinned: bool,
}
