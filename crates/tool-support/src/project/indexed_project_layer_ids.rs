use super::indexed_project::IndexedProject;
use std::sync::Arc;

impl IndexedProject {
    pub(crate) fn layer_ids(&self) -> Result<Arc<Vec<String>>, String> {
        Ok(self.layer_view()?.ids)
    }
}
