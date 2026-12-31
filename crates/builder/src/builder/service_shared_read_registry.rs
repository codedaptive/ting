use std::sync::Arc;

use super::service_shared::ServiceShared;
use ::store::registry::{Registry, RegistryState};
use ::store::StoreError;

impl ServiceShared {
    pub(super) fn read_registry(&self) -> Result<(Arc<Registry>, RegistryState), StoreError> {
        let mut registry = self.registry();
        let mut state = registry.read();
        if matches!(state, Err(StoreError::RegistryReplaced { .. })) {
            registry = self.reopen_registry(&registry)?;
            state = registry.read();
        }
        Ok((registry, state?))
    }
}
