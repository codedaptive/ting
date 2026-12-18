//! `LayeredStore::unpinned_shadow`: gather what the overlay hides in its base, with no pin check.

use std::collections::HashSet;

use persistence_kit::TypedValue;

use super::in_place_references::in_place_references;
use super::layered_store::LayeredStore;
use super::shadowed_paths::shadowed_paths;
use super::shadowed_reads::ShadowedReads;
use super::stat_paths::stat_paths;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::database::query::query_mapped::query_mapped;
use crate::row::{edge_from_row, unresolved_reference_from_row};

impl LayeredStore {
    /// The `ShadowedReads` of the overlay as it is now, built afresh with no pin check and no cache: what a write on
    /// a layer whose pin is stale reads, since writes never check the pin (`LayeredStore::write_shadow`). Every base
    /// row is read through `IndexRead`, so over a base that is itself an overlay it is what that base's merged view
    /// answers: the stat paths (`stat_paths`), the nodes at each content-shadowed path, the shadowed paths less the
    /// stat paths (`nodes_by_file`), the nodes elsewhere whose id the overlay holds (`nodes_by_ids`: a single index's
    /// node write replaces such a row), and the overlay references that answer in place of base rows
    /// (`in_place_references`).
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
        let replaced: Vec<_> =
            self.base.nodes_by_ids(&ids)?.into_iter().filter(|node| !shadow.hides_content(&node.file_path)).collect();
        let shadow = shadow.with_replaced(replaced);
        let in_place = in_place_references(&self.overlay, &*self.base, &shadow)?;
        Ok(shadow.with_in_place(in_place))
    }

    /// The ids of the overlay's own nodes, read with only the `id` column.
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

    /// The keys of the overlay's `edge_overrides`. Its columns are the `edges` key columns, so a row reads as an
    /// `Edge` with no metadata or provenance.
    fn edge_overrides(&self) -> Result<HashSet<EdgeKey>, StoreError> {
        let rows = query_mapped(self.overlay.rows().as_ref(), "edge_overrides", None, &[], None, edge_from_row)?;
        Ok(rows.iter().map(EdgeKey::from).collect())
    }

    /// The keys of the overlay's `reference_overrides`, read as `unresolved_refs` key columns.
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
