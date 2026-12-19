use super::OpenProjects;
use std::time::Duration;

impl OpenProjects {
    pub fn with_status_read_bound(mut self, bound: Duration) -> OpenProjects {
        self.status_read_bound = bound;
        self
    }
}
