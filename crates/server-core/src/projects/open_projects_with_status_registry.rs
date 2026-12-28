use super::{OpenProjects, StatusRegistryState};

impl OpenProjects {
    pub fn with_status_registry(mut self, read: StatusRegistryState) -> OpenProjects {
        self.status_registry = Some(read);
        self
    }
}
