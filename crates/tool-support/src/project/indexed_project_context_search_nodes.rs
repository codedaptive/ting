use super::IndexedProject;
use ::search::search::rank::SearchLimit;
use ::search::search::rank::SearchResult;
use ::shared::NodeKind;

impl IndexedProject {
    pub fn context_search_nodes(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        self.search_nodes_limited(query, kinds, false, SearchLimit::Count(limit))
    }
}
