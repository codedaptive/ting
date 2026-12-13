//! `GraphQueryManager::get_file_dependencies`: the files a file depends on.

use super::graph_query_manager::GraphQueryManager;

impl GraphQueryManager<'_> {
    /// Paths of the files `file_path` depends on, through the symbol graph: every edge kind but `contains` from
    /// its symbols into another file's. Not `imports` alone: an `imports` edge joins a file to its own import
    /// declarations, so it never leaves the file.
    pub fn get_file_dependencies(&self, file_path: &str) -> Vec<String> {
        self.reader.dependency_file_paths(file_path)
    }
}
