use std::sync::Arc;

use ::shared::FileSource;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn with_file_source(self, files: Arc<dyn FileSource>) -> IndexedProject {
        IndexedProject { files, ..self }
    }
}
