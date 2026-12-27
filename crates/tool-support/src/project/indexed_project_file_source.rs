use ::shared::FileSource;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn file_source(&self) -> &dyn FileSource {
        self.files.as_ref()
    }
}
