use super::Engine;
use crate::maintenance::{wall_clock_ms, LastCall};
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use std::path::Path;
use std::sync::{Arc, Mutex};

impl Engine {
    pub fn new(registry: impl Into<Arc<ToolRegistry>>, projects: OpenProjects) -> Engine {
        Engine {
            lineage_over: None,
            state_dir: None,
            registry: registry.into(),
            projects: Arc::new(projects),
            last_call: Arc::new(LastCall::new(wall_clock_ms())),
            fault_log: None,
            savings_dir: None,
            builder: None,
            ensures_started: Arc::default(),
            builder_guidance: Mutex::new(Default::default()),
            vcs_root: Arc::new(|path: &Path| ::shared::git::working_copy_root(&::shared::git::default_vcs(), path)),
        }
    }
}
