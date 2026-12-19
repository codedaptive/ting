use super::BuilderGuidance;
use crate::builder::ProjectBuilder;
use crate::maintenance::LastCall;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct Engine {
    pub(crate) state_dir: Option<std::path::PathBuf>,
    pub registry: Arc<ToolRegistry>,
    pub projects: Arc<OpenProjects>,
    pub last_call: Arc<LastCall>,
    pub fault_log: Option<Arc<dyn ::host_lock::fault_log::FaultLog>>,
    pub savings_dir: Option<PathBuf>,
    pub builder: Option<Arc<dyn ProjectBuilder>>,
    pub(crate) ensures_started: Arc<Mutex<HashSet<(PathBuf, Option<String>)>>>,
    pub(crate) builder_guidance: Mutex<BuilderGuidance>,
}
