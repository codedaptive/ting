use super::IndexedProject;
use ::shared::NodeKind;
use ::search::search::rank::{search_nodes_on_catalog, SearchLimit};
use ::search::search::rank::SearchOptions;
use ::search::search::rank::SearchResult;

impl IndexedProject {
    pub fn context_search_nodes(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let view = self.layer_view()?;
        let mut reader = self.search()?;
        let had_reader = reader.is_some();
        let catalog = self.catalog()?;
        let store = self.graph.store();
        self.probe_read(store);
        let results = search_nodes_on_catalog(
            store,
            &catalog,
            &mut reader,
            query,
            &SearchOptions {
                kinds: kinds.to_vec(),
                limit,
                deprioritized: self.deprioritized_paths(),
                layer_node_ids: Some(view.ids),
                view_totals: view.totals,
                ..self.search_options.clone()
            },
            SearchLimit::Count(limit),
        )?;
        if had_reader && reader.is_none() {
            return Err(format!("context search: full-text search failed for {query:?}"));
        }
        Ok(results)
    }
}
