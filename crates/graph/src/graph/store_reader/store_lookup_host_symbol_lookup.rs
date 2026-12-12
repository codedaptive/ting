//! `SymbolLookupHost` for `StoreLookupHost`.

use ::shared::Node;
use crate::graph::reader::GraphReader;
use crate::graph::symbol_lookup::SymbolLookupHost;
use ::search::search::corpus::SearchReader;
use ::search::search::rank::search_nodes;
use ::search::search::rank::SearchOptions;

use super::store_lookup_host::StoreLookupHost;

impl SymbolLookupHost for StoreLookupHost {
    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.graph.nodes_by_name(name)
    }

    fn search_nodes(&self, query: &str, limit: usize) -> Vec<Node> {
        let mut state = match self.search.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        let (catalog, reader) = &mut *state;
        if reader
            .as_mut()
            .is_some_and(|held| matches!(held.is_current(&self.graph.store), Ok(false)))
        {
            *reader = None;
        }
        if reader.is_none() {
            match SearchReader::open_current(&self.db_path, &self.graph.store) {
                Ok(opened) => *reader = opened,
                Err(err) => self.keep_error(err),
            }
        }
        let options = SearchOptions {
            limit,
            ..self.options.clone()
        };
        match search_nodes(&self.graph.store, catalog, reader, query, &options) {
            Ok(results) => results.into_iter().map(|r| r.node).collect(),
            Err(err) => {
                self.keep_error(err);
                Vec::new()
            }
        }
    }

    /// The graph's `generated_file_predicate`: flagged by the index among `paths`, or named like a generator's output.
    fn generated_file_predicate(&self, paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_> {
        self.graph.generated_file_predicate(paths)
    }
}
