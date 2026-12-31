use super::BuilderGuidance;
use crate::builder::ProjectBuilder;
use crate::maintenance::LastCall;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub struct Engine {
    pub(crate) end_measurements: Arc<dyn Fn() + Send + Sync>,
    pub(crate) layered_levels: Arc<dyn Fn(&Path) -> usize + Send + Sync>,
    pub(crate) lineage_over: Option<Arc<dyn Fn(&Path) -> Option<usize> + Send + Sync>>,
    pub(crate) state_dir: Option<std::path::PathBuf>,
    pub registry: Arc<ToolRegistry>,
    pub projects: Arc<OpenProjects>,
    pub last_call: Arc<LastCall>,
    pub fault_log: Option<Arc<dyn ::host_lock::fault_log::FaultLog>>,
    pub savings_dir: Option<PathBuf>,
    pub builder: Option<Arc<dyn ProjectBuilder>>,
    pub(crate) builder_guidance: Mutex<BuilderGuidance>,
    pub(crate) vcs_root: Arc<dyn Fn(&Path) -> Option<PathBuf> + Send + Sync>,
}
