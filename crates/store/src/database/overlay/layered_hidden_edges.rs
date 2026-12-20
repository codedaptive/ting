use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ::shared::{Edge, EdgeKind};

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

impl LayeredStore {
    pub(in crate::database) fn hidden_edges_and_duplicates(
        &self,
        shadow: &Arc<ShadowedReads>,
    ) -> Result<(Vec<Edge>, Vec<Edge>), StoreError> {
        self.clear_caches_on_reconnect();
        let Some(key) = self.shadow_cache.key_of(shadow) else {
            return self.collect_hidden_edges(shadow);
        };
        let edges = self.hidden_edges_memo.get_or_build(key, || self.collect_hidden_edges(shadow).map(Arc::new))?;
        Ok((*edges).clone())
    }

    pub(super) fn collect_hidden_edges(
        &self,
        shadow: &ShadowedReads,
    ) -> Result<(Vec<Edge>, Vec<Edge>), StoreError> {
        let base = &*self.base;
        let ids: Vec<&str> = shadow.nodes.iter().map(|node| node.id.as_str()).collect();
        let mut edges: HashMap<EdgeKey, Edge> = HashMap::new();
        for edge in base.edges_out_of(&ids, &[])?.into_iter().chain(base.edges_into(&ids, &[])?) {
            edges.entry(EdgeKey::from(&edge)).or_insert(edge);
        }
        if !shadow.edge_overrides.is_empty() {
            let sources: HashSet<&str> = shadow.edge_overrides.iter().map(|k| k.source.as_str()).collect();
            let kinds: HashSet<EdgeKind> = shadow.edge_overrides.iter().map(|k| k.kind).collect();
            let sources: Vec<&str> = sources.into_iter().collect();
            let kinds: Vec<EdgeKind> = kinds.into_iter().collect();
            for edge in base.edges_out_of(&sources, &kinds)? {
                let key = EdgeKey::from(&edge);
                if shadow.edge_overrides.contains(&key) {
                    edges.entry(key).or_insert(edge);
                }
            }
        }
        Ok((edges.into_values().collect(), self.duplicate_edges(shadow)?))
    }

    fn duplicate_edges(&self, shadow: &ShadowedReads) -> Result<Vec<Edge>, StoreError> {
        let overlay = self.overlay.edges_of_kind(&[])?;
        let sources: HashSet<&str> = overlay
            .iter()
            .filter(|edge| !shadow.hides_node(&edge.source) && !shadow.hides_node(&edge.target))
            .map(|edge| edge.source.as_str())
            .collect();
        if sources.is_empty() {
            return Ok(Vec::new());
        }
        let sources: Vec<&str> = sources.into_iter().collect();
        let visible: HashSet<EdgeKey> = self
            .base
            .edges_out_of(&sources, &[])?
            .iter()
            .filter(|edge| !shadow.hides_edge(edge))
            .map(EdgeKey::from)
            .collect();
        Ok(overlay.into_iter().filter(|edge| visible.contains(&EdgeKey::from(edge))).collect())
    }
}
