use std::collections::HashSet;

use persistence_kit::TypedValue;

use super::layered_store::LayeredStore;
use super::overlay_node_pairs::overlay_node_pairs;
use super::overlay_overrides::overlay_overrides;
use super::replaced_of::replaced_of;
use super::shadowed_paths::shadowed_paths;
use super::shadowed_reads::ShadowedReads;
use super::stat_paths::stat_paths;
use super::with_in_place_references::with_in_place_references;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn unpinned_shadow(&self) -> Result<ShadowedReads, StoreError> {
        #[cfg(test)]
        self.shadow_builds.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let paths = shadowed_paths(&self.overlay)?;
        let stat = stat_paths(&self.overlay, &*self.base)?;
        let mut nodes = Vec::new();
        for path in paths.difference(&stat) {
            nodes.extend(self.base.nodes_by_file(path)?);
        }
        let (edges, references) = overlay_overrides(&self.overlay)?;
        let shadow = ShadowedReads::new(paths, nodes, edges, references).with_stat_paths(stat);
        let ids = self.overlay_node_ids()?;
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        let mut pairs = overlay_node_pairs(&self.overlay)?;
        if !pairs.is_empty() {
            let held: HashSet<_> = ids.iter().copied().collect();
            pairs.retain(|pair| held.contains(pair.layer_node_id.as_str()));
        }
        let shadow = shadow.with_pairs(pairs);
        let replaced = replaced_of(&*self.base, &shadow, &ids)?;
        with_in_place_references(&self.overlay, &*self.base, shadow.with_replaced(replaced))
    }

    fn overlay_node_ids(&self) -> Result<Vec<String>, StoreError> {
        let rows = self
            .overlay
            .rows()
            .query_projected("nodes", &["id"], None, &[], None, None)
            .map_err(StoreError::Kit)?;
        Ok(rows
            .into_iter()
            .filter_map(|row| match row.get("id") {
                Some(TypedValue::Text(id)) => Some(id.clone()),
                _ => None,
            })
            .collect())
    }
}
