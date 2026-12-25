use ::store::location::search_index_file_path;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn search_sidecar_present(&self) -> bool {
        search_index_file_path(&self.search_path).is_file()
    }
}
