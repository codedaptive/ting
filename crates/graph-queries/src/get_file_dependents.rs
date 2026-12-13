//! `GraphQueryManager::get_file_dependents`: the files that depend on a file.

use super::graph_query_manager::GraphQueryManager;

impl GraphQueryManager<'_> {
    /// Paths of the files that depend on `file_path`, through the symbol graph (every edge kind but `contains`
    /// into its symbols from another file's), the inverse of `get_file_dependencies`.
    pub fn get_file_dependents(&self, file_path: &str) -> Vec<String> {
        self.reader.dependent_file_paths(file_path)
    }
}
