use ::shared::NodeKind;
use ::search::search::rank::search_nodes_on_catalog;
use ::search::search::rank::SearchLimit;
use ::search::search::rank::SearchOptions;
use ::search::search::rank::SearchResult;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub(crate) fn search_nodes_limited(
        &self,
        query: &str,
        kinds: &[NodeKind],
        unknown_kind: bool,
        limit: SearchLimit,
    ) -> Result<Vec<SearchResult>, String> {
        let options = SearchOptions {
            kinds: kinds.to_vec(),
            unknown_kind,
            deprioritized: self.deprioritized_paths(),
            layer_node_ids: self.base.is_some().then(|| self.layer_ids()).transpose()?,
            ..self.search_options.clone()
        };
        let store = self.graph.store();
        let reader = self.search();
        let catalog = self.catalog()?;
        self.probe_read(store);
        match reader {
            Ok(mut reader) => search_nodes_on_catalog(store, &catalog, &mut reader, query, &options, limit),
            Err(_) => search_nodes_on_catalog(store, &catalog, &mut None, query, &options, limit),
        }
    }
}
