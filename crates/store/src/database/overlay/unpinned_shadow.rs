use std::collections::HashSet;

use persistence_kit::TypedValue;

use super::layered_store::LayeredStore;
use super::replaced_of::replaced_of;
use super::shadowed_paths::shadowed_paths;
use super::shadowed_reads::ShadowedReads;
use super::stat_paths::stat_paths;
use super::with_in_place_references::with_in_place_references;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::database::query::query_mapped::query_mapped;
use crate::row::{edge_from_row, unresolved_reference_from_row};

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
        let shadow =
            ShadowedReads::new(paths, nodes, self.edge_overrides()?, self.reference_overrides()?).with_stat_paths(stat);
        let ids = self.overlay_node_ids()?;
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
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

    fn edge_overrides(&self) -> Result<HashSet<EdgeKey>, StoreError> {
        let rows = query_mapped(self.overlay.rows().as_ref(), "edge_overrides", None, &[], None, edge_from_row)?;
        Ok(rows.iter().map(EdgeKey::from).collect())
    }

    fn reference_overrides(&self) -> Result<HashSet<ReferenceKey>, StoreError> {
        let rows = query_mapped(
            self.overlay.rows().as_ref(),
            "reference_overrides",
            None,
            &[],
            None,
            unresolved_reference_from_row,
        )?;
        Ok(rows.iter().map(ReferenceKey::from).collect())
    }
}
