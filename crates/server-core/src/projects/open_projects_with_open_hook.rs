use super::OpenProjects;
use std::path::Path;
use std::sync::Arc;

impl OpenProjects {
    pub fn with_open_hook(self, hook: Arc<dyn Fn(&Path, Option<&str>) + Send + Sync>) -> OpenProjects {
        OpenProjects {
            open_hook: Some(hook),
            ..self
        }
    }
}
