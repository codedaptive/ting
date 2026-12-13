//! `StoreGraph::generated_file_predicate`.

use std::collections::HashSet;

use ::shared::is_generated_file;

use super::store_graph::StoreGraph;

impl StoreGraph {
    /// The fork's `generatedPredicateFor`: a path the index flagged generated (its header said so) among `paths`,
    /// read once here, or one whose name follows a generator's convention (`is_generated_file`). A path outside
    /// `paths` is judged by its name alone. A file the store cannot read counts as not flagged; the error waits for
    /// `take_error`.
    pub fn generated_file_predicate(&self, paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_> {
        let unique: HashSet<&str> = paths.iter().map(String::as_str).collect();
        let flagged: HashSet<String> = unique
            .into_iter()
            .filter(|path| {
                let record = self.settle(self.store.file_by_path(path), None);
                record.is_some_and(|f| f.generated == Some(true))
            })
            .map(str::to_string)
            .collect();
        Box::new(move |path: &str| flagged.contains(path) || is_generated_file(path))
    }
}
