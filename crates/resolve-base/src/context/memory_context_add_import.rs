use super::MemoryContext;

impl MemoryContext {
    pub fn add_import(&mut self, from_file: &str, to_file: &str) {
        if from_file != to_file {
            self.importers.entry(to_file.into()).or_default().insert(from_file.into());
        }
    }
}
