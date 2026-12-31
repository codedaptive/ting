use std::sync::Arc;

use super::service_shared::ServiceShared;
use ::store::registry::Registry;
use ::store::StoreError;

impl ServiceShared {
    pub(super) fn reopen_registry(&self, replaced: &Arc<Registry>) -> Result<Arc<Registry>, StoreError> {
        let mut current = self.registry_handle.lock().unwrap_or_else(|e| e.into_inner());
        if Arc::ptr_eq(&current, replaced) {
            let now = i64::try_from(self.options.clock.now_ms()).unwrap_or(i64::MAX);
            *current = Arc::new(Registry::open_rebuilding(&self.options.state_dir, now)?);
        }
        Ok(current.clone())
    }
}
