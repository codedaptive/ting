use super::IndexedProject;
use ::search::search::rank::NodeCatalog;
use std::sync::{Arc, PoisonError};

impl IndexedProject {
    pub(crate) fn catalog(&self) -> Result<Arc<NodeCatalog>, String> {
        let store = self.graph.store();
        let current = store
            .revision()
            .map_err(|err| format!("node catalog: reading the revision: {err}"))?;
        {
            let slot = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            if slot.loaded_revision() == Some(current) {
                return Ok(Arc::clone(&slot));
            }
        }
        let mut fresh = NodeCatalog::default();
        fresh.refresh(store)?;
        let fresh = Arc::new(fresh);
        let mut slot = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.loaded_revision() < fresh.loaded_revision() {
            *slot = Arc::clone(&fresh);
        }
        Ok(fresh)
    }
}
