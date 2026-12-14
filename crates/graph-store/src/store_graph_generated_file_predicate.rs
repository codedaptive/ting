//! `StoreGraph::generated_file_predicate`.

use super::store_graph::StoreGraph;

impl StoreGraph {
    /// The fork's `generatedPredicateFor`: a path the index flagged generated (its header said so) among `paths`,
    /// read once here, or one whose name follows a generator's convention (`is_generated_file`). A path outside
    /// `paths` is judged by its name alone. A file the store cannot read counts as not flagged; the error waits for
    /// `take_error`.
    pub fn generated_file_predicate(&self, paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_> {
        graph_lookup::generated_files(&self.store, paths, |error| self.record_error(error.into()))
    }
}
