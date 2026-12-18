use super::{CliCommandRequest, FreshSync, LayerState};
use crate::projects::OpenProjects;
use std::path::PathBuf;
use std::sync::Arc;

pub struct CliCommandCall<'a> {
    pub request: &'a CliCommandRequest,
    pub index_root: PathBuf,
    pub layer_state: Option<LayerState>,
    pub rebuild_in_progress: bool,
    pub projects: Arc<OpenProjects>,
    pub fresh_sync: Option<Arc<dyn FreshSync>>,
    pub savings: Option<crate::savings::HostSavings>,
}
