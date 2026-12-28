use super::OpenProjects;
use std::time::Duration;

impl OpenProjects {
    pub fn status_read_bound(&self) -> Duration {
        self.status_read_bound
    }
}
