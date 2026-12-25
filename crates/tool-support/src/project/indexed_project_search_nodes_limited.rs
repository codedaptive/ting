use ::shared::NodeKind;
use ::search::search::rank::search_nodes_on_catalog;
use ::search::search::rank::SearchLimit;
use ::search::search::rank::SearchOptions;
use ::search::search::rank::SearchResult;

use super::indexed_project::IndexedProject;
use super::indexed_project_layer_view::search_in_one_state;

impl IndexedProject {
    pub(crate) fn search_nodes_limited(
        &self,
        query: &str,
        kinds: &[NodeKind],
        unknown_kind: bool,
        limit: SearchLimit,
    ) -> Result<Vec<SearchResult>, String> {
        search_in_one_state(self.graph.store(), |store| {
            let catalog = self.catalog()?;
            let view = self.layer_view_in(store)?;
            let options = SearchOptions {
                kinds: kinds.to_vec(),
                unknown_kind,
                deprioritized: self.deprioritized_paths(),
                layer_node_ids: Some(view.ids),
                view_totals: view.totals,
                ..self.search_options.clone()
            };
            let reader = self.search();
            self.probe_read(store);
            match reader {
                Ok(mut reader) => search_nodes_on_catalog(store, &catalog, &mut reader, query, &options, limit),
                Err(_) => search_nodes_on_catalog(store, &catalog, &mut None, query, &options, limit),
            }
        })
    }
}
