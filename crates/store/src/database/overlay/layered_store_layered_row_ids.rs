use std::collections::HashMap;

use super::encode::encode;
use ::shared::{Edge, UnresolvedReference};

use super::layered_edge_by_id::layered_edge_by_id;
use super::layered_reference_by_id::layered_reference_by_id;
use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use super::merged_edges_with_ids::merged_edges_with_ids;
use super::merged_node_row_ids::merged_node_row_ids;
use crate::database::base::store_error::StoreError;

/// The merged view, after the pin check (`shadowed_reads`). The edge lists ask the base and the overlay the same
/// question and merge the answers (`merged_edges_with_ids`): base rows first, in the base's order, then the overlay's.
/// The lookups by id are `layered_edge_by_id` and `layered_reference_by_id`, which a write calls with `write_shadow`;
/// the node row ids are `merged_node_row_ids`.
impl LayeredRowIds for LayeredStore {
    fn edges_out_of_with_ids(&self, sources: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let base = self.base.edges_out_of_with_ids(sources)?;
        Ok(merged_edges_with_ids(&shadow, self.depth, base, self.overlay.edges_out_of_with_ids(sources)?))
    }

    fn edges_into_with_ids(&self, targets: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let base = self.base.edges_into_with_ids(targets)?;
        Ok(merged_edges_with_ids(&shadow, self.depth, base, self.overlay.edges_into_with_ids(targets)?))
    }

    fn edge_by_row_id(&self, id: i64) -> Result<Option<Edge>, StoreError> {
        layered_edge_by_id(self, &*self.shadowed_reads()?, id)
    }

    fn reference_by_row_id(&self, id: i64) -> Result<Option<UnresolvedReference>, StoreError> {
        layered_reference_by_id(self, &*self.shadowed_reads()?, id)
    }

    fn node_row_ids(&self, ids: &[&str]) -> Result<Vec<(i64, String)>, StoreError> {
        merged_node_row_ids(self, &*self.shadowed_reads()?, ids)
    }

    fn node_targets_by_names(&self, names: &[&str]) -> Result<Vec<(i64, String, String)>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut targets = self.base.node_targets_by_names(names)?;
        targets.retain(|(_, id, _)| !shadow.hides_node_row(id));
        let overlay = self.overlay.node_targets_by_names(names)?;
        let replaced: Vec<_> = overlay
            .iter()
            .filter(|(_, id, _)| shadow.replaces_node(id) && !shadow.hides_node(id))
            .map(|(_, id, _)| id.as_str())
            .collect();
        let base_ids: HashMap<_, _> = self.base.node_row_ids(&replaced)?.into_iter().map(|(row, id)| (id, row)).collect();
        targets.extend(overlay.into_iter().map(|(local, id, name)| {
            let row = base_ids.get(&id).copied().unwrap_or_else(|| encode(self.depth, local));
            (row, id, name)
        }));
        Ok(targets)
    }
}
