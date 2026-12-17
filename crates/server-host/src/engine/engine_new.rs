//! `Engine::new`.

use super::Engine;
use crate::maintenance::{wall_clock_ms, LastCall};
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use std::sync::{Arc, Mutex};

impl Engine {
    /// An engine serving the tools in `registry` with the open-project table `projects`, and no builder
    /// (`with_builder` gives it one).
    pub fn new(registry: impl Into<Arc<ToolRegistry>>, projects: OpenProjects) -> Engine {
        Engine {
            state_dir: None,
            registry: registry.into(),
            projects: Arc::new(projects),
            last_call: Arc::new(LastCall::new(wall_clock_ms())),
            builder: None,
            builder_guidance: Mutex::new(Default::default()),
        }
    }
}
