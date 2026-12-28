use std::sync::Arc;

use ::shared::FileSource;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn file_source_arc(&self) -> Arc<dyn FileSource> {
        Arc::clone(&self.files)
    }
}
