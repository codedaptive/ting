//! `SymbolLookupHost`: the reads a symbol lookup needs.

use ::shared_model::Node;

/// The slice of the index a symbol lookup reads. Full-text search is not this module's: the host supplies it.
pub trait SymbolLookupHost {
    /// Nodes with this exact name, ordered by file path, start line, id.
    fn nodes_by_name(&self, name: &str) -> Vec<Node>;
    /// The full-text search's top `limit` hits for `query`, in rank order.
    fn search_nodes(&self, query: &str, limit: usize) -> Vec<Node>;
    /// A test for generated files (`.pb.go` and friends) among `paths`.
    fn generated_file_predicate(&self, paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_>;
}
