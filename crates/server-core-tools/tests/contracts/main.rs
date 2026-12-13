mod commands;
mod guidance;
mod schemas;
mod registry;

use std::path::Path;
use std::sync::Arc;
use tool_protocol::{ProjectHandle, Projects};

struct NoProjects;

impl Projects for NoProjects {
    fn open(&self, _: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
        panic!("registration must not open a project")
    }

    fn open_in(&self, _: &Path, _: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
        panic!("registration must not open a project")
    }
}
