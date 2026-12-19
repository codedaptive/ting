use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn close(self) -> Result<(), String> {
        drop(self.search);
        self.graph.close().map_err(|err| err.to_string())
    }
}
