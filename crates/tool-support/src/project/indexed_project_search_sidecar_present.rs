use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn search_sidecar_present(&self) -> bool {
        self.search_path.is_file()
    }
}
