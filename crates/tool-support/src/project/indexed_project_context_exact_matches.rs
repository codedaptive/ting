use super::IndexedProject;
use ::shared::NodeKind;
use ::search::search::rank::SearchResult;
impl IndexedProject {
    pub fn context_exact_matches(
        &self,
        names: &[String],
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let store = self.graph.store();
        let candidates = {
            let catalog = self.catalog()?;
            catalog.context_candidates(names, kinds, limit, &|ids| {
                store.nodes_by_ids(ids).map_err(|e| e.to_string())
            })?
        };
        let ids = candidates.iter().map(|c| c.id.as_str()).collect::<Vec<_>>();
        let nodes = store
            .nodes_by_ids(&ids)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|node| (node.id.clone(), node))
            .collect::<std::collections::HashMap<_, _>>();
        Ok(candidates
            .into_iter()
            .filter_map(|c| {
                nodes.get(&c.id).cloned().map(|node| SearchResult {
                    node,
                    score: c.score,
                })
            })
            .collect())
    }
}
