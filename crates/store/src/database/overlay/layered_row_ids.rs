//! `LayeredRowIds`: the edges, references and node row ids of a layer, in its own layered id space. A `pub trait`
//! in a module code outside the crate cannot name, so only the crate implements it, as `LayerDepth`.

use ::shared::{Edge, UnresolvedReference};

use crate::database::base::store_error::StoreError;

/// Row-id lookups in the layered id space the layer's merged reads (`references_from`, `pending_references_after`,
/// `node_catalog_after`) hand out: a base row keeps its id, the layer's own row is `encode(depth, local)`, and an
/// overlay copy that answers in place of a base reference answers with that base row's id (`ShadowedReads::in_place`).
/// Every id taken or handed out is in that space, and only rows the layer shows are answered: a hidden row, or an id
/// naming no row the layer shows, is absent. `Store` answers its own rows (`store_layered_row_ids`); `LayeredStore`
/// answers its merged view (`layered_store_layered_row_ids`). The order of the edge lists is unspecified: callers
/// that need one sort.
pub trait LayeredRowIds {
    /// Every edge of any kind out of any of `sources`, each with its layered row id.
    fn edges_out_of_with_ids(&self, sources: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError>;

    /// Every edge of any kind into any of `targets`, each with its layered row id.
    fn edges_into_with_ids(&self, targets: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError>;

    /// The edge with layered row id `id`, or `None` when the layer shows no edge with that id.
    fn edge_by_row_id(&self, id: i64) -> Result<Option<Edge>, StoreError>;

    /// The reference with layered row id `id`, its `row_id` set to `id`, or `None` when the layer shows no reference
    /// with that id.
    fn reference_by_row_id(&self, id: i64) -> Result<Option<UnresolvedReference>, StoreError>;

    fn references_by_row_ids(&self, ids: &[i64]) -> Result<Vec<UnresolvedReference>, StoreError> {
        let mut out = Vec::with_capacity(ids.len());
        for &id in ids {
            if let Some(r) = self.reference_by_row_id(id)? {
                out.push(r);
            }
        }
        Ok(out)
    }

    /// `(layered node row id, node id)` for each node of `ids` the layer shows, in no particular order: the `row_id`
    /// its merged node catalog (`node_catalog_after`) gives that node.
    fn node_row_ids(&self, ids: &[&str]) -> Result<Vec<(i64, String)>, StoreError>;

    fn node_targets_by_names(&self, names: &[&str]) -> Result<Vec<(i64, String, String)>, StoreError>;
}
