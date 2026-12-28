use super::OpenProjects;
use ::store::registry::RegistryState;
use std::sync::Arc;

impl OpenProjects {
    pub fn status_registry_state(&self) -> Option<Arc<RegistryState>> {
        self.status_registry.as_ref()?().map(Arc::new)
    }
}
