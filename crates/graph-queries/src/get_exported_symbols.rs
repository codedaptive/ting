//! `GraphQueryManager::get_exported_symbols`: what a file exports.

use ::shared_model::Node;

use super::graph_query_manager::GraphQueryManager;

impl GraphQueryManager<'_> {
    /// The nodes of `file_path` marked exported, in the file's order (start line, id).
    pub fn get_exported_symbols(&self, file_path: &str) -> Vec<Node> {
        self.reader
            .nodes_by_file(file_path)
            .into_iter()
            .filter(|n| n.is_exported == Some(true))
            .collect()
    }
}
