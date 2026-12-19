use ::search::search::corpus::search_sidecar_path;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn search_sidecar_present(&self) -> bool {
        search_sidecar_path(&self.search_path).is_file()
    }
}
