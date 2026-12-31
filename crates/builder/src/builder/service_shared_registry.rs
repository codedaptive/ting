use std::sync::Arc;

use super::service_shared::ServiceShared;
use ::store::registry::Registry;

impl ServiceShared {
    pub(super) fn registry(&self) -> Arc<Registry> {
        self.registry_handle.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
