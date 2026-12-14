//! Serve symbol lookups and open the sidecar reader on demand.
use crate::IndexedProject;
use graph::graph::reader::GraphReader;
use graph::graph::symbol_lookup::SymbolLookupHost;
use search::search::corpus::SearchReader;
use shared::Node;
use std::sync::{MutexGuard, PoisonError};
use store::StoreError;

impl SymbolLookupHost for IndexedProject {
    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.graph.nodes_by_name(name)
    }

    /// `search_nodes` over every kind, nodes only. A failed search yields the lookup's neutral value, but
    /// retains the failure in the graph's first-error slot so the handler reports it on this call.
    fn search_nodes(&self, query: &str, limit: usize) -> Vec<Node> {
        match search_api::SearchRead::search_nodes(self, query, &[], limit) {
            Ok(hits) => hits.into_iter().map(|hit| hit.node).collect(),
            Err(reason) => {
                self.graph.record_error(StoreError::Unreadable { path: self.db_path.clone(), reason });
                Vec::new()
            }
        }
    }

    fn generated_file_predicate(&self, paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_> {
        self.graph.generated_file_predicate(paths)
    }
}

impl IndexedProject {
    /// The search sidecar's reader, held for the caller's search (a `SearchReader` answers one call at a time): the
    /// sidecar of `search_path`, the project's own index, or the bottom index's on an overlay, which has none.
    /// While there is none, this tries to open one first, which costs a file check while there is no file:
    /// `Ok` holding `None` is no sidecar (search by LIKE and fuzzy only, as the fork with FTS5 unavailable), and an
    /// error is a sidecar that is there but cannot be read, which the caller reports or searches without.
    pub fn search(&self) -> Result<MutexGuard<'_, Option<SearchReader>>, String> {
        let mut slot = self.search.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            *slot = SearchReader::open(&self.search_path)?;
        }
        Ok(slot)
    }
}
