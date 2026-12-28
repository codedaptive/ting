use super::{CliCommandRequest, FreshSync, LayerState, QueuePlace};
use crate::projects::OpenProjects;
use std::path::PathBuf;
use std::sync::Arc;

pub struct CliCommandCall<'a> {
    pub status_registry: Option<Arc<::store::registry::RegistryState>>,
    pub request: &'a CliCommandRequest,
    pub deadline: crate::deadline::Deadline,
    pub not_read_in_time: Vec<&'static str>,
    pub index_root: PathBuf,
    pub layer_state: Option<LayerState>,
    pub queue_place: Option<QueuePlace>,
    pub index_built: Option<bool>,
    pub rebuild_in_progress: bool,
    pub projects: Arc<OpenProjects>,
    pub fresh_sync: Option<Arc<dyn FreshSync>>,
    pub savings: Option<crate::savings::HostSavings>,
}
