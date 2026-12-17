//! Look up definitions and segment seeds for the current query.
use tool_protocol::ProjectHandle;
use search_api::SegmentMatch;
use search_api::SearchResult;
use crate::IndexedProject;
use search_rank::{search_nodes, SearchOptions};
use search_segments::extract_segment_search_words;
use shared_model::NodeKind;
use std::sync::PoisonError;
use tool_support_segments::verify_segment_names;

use search_api::{ContextRead, RankingPaths};

impl ContextRead for IndexedProject {
    fn context_search_nodes(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let layer_node_ids = self.base.is_some().then(|| self.layer_ids()).transpose()?;
        let mut reader = self.sidecar()?;
        let had_reader = reader.is_some();
        let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
        let results = search_nodes(
            self.graph.store(),
            self.graph.store(),
            &mut catalog,
            &mut reader,
            query,
            &SearchOptions {
                kinds: kinds.to_vec(),
                limit,
                deprioritized: self.deprioritized_paths(),
                layer_node_ids,
                ..self.search_options.clone()
            },
        )?;
        // The ranker drops an existing reader only after an FTS failure. Holding its lock makes that transition
        // attributable to this search. Starting without a reader still permits the normal LIKE/fuzzy channels.
        // The ranker discards the FTS cause, so this transition can report only a generic context error.
        if had_reader && reader.is_none() {
            return Err(format!("context search: full-text search failed for {query:?}"));
        }
        Ok(results)
    }

    fn context_exact_matches(
        &self,
        names: &[String],
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let store = self.graph.store();
        let candidates = {
            let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            catalog.refresh(store, store)?;
            catalog.context_candidates(names, kinds, limit)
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
            .filter_map(|c| nodes.get(&c.id).cloned().map(|node| SearchResult { node, score: c.score }))
            .collect())
    }

    /// The verified segment matches for `words`, at most `limit`, in the order the catalog proposes them.
    fn segment_matches(&self, words: &[String], limit: usize) -> Result<Vec<SegmentMatch>, String> {
        // The catalog lock is released before any store lookup.
        let proposed = {
            let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            catalog.refresh(self.graph.store(), self.graph.store())?;
            catalog.segment_seed_names(words)
        };
        verify_segment_names(proposed, limit, |name| {
            self.graph.store().nodes_by_name(name).map_err(|e| e.to_string())
        })
    }

    fn context_segment_seeds(&self, query: &str) -> Result<Vec<String>, String> {
        const SEEDS: usize = 8;
        Ok(self
            .segment_matches(&extract_segment_search_words(query), SEEDS)?
            .into_iter()
            .map(|m| m.name)
            .collect())
    }
}
