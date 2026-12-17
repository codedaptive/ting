use crate::LayeredStore;
use graph_api::EdgeReads;
use graph_api::EdgeWrites;
use graph_api::LayeredRowIds;
use graph_data::EdgeKey;
use graph_data::GraphError;
use shared_model::Edge;
use shared_model::EdgeKind;
use shared_model::UnresolvedReference;
use std::cmp::Ordering;
use store_kit::StoreError;
use store_merge::merged_edges;
use store_merge::merged_edges_with_ids;
use store_merge::merged_node_row_ids;
use store_overrides::delete_merged_edges;
use store_overrides::layered_edge_by_id;
use store_overrides::layered_edge_keys;
use store_overrides::layered_reference_by_id;
use store_row::ABSENT_COORDINATE;
use store_shadow::encode;

/// Each read asks the base and the overlay the same question and merges the answers (`merged_edges`), after the pin
/// check (`shadowed_reads`). `edges_out` and `edges_in` order the merged rows as the single `Store` does; the batched
/// `edges_out_of` and `edges_into` order them by (endpoint, kind), which `Store` leaves unordered. Ties go base rows
/// first: the order a single index gives after a sync, which appends rewritten rows. `edges_of_kind` answers the
/// base's rows, then the overlay's.
impl EdgeReads for LayeredStore {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut edges =
            merged_edges(&shadow, self.stack.base.edges_out(id, kinds)?, self.stack.overlay.edges_out(id, kinds)?);
        edges.sort_by(|a, b| by_kind_then(a, b, &a.target, &b.target));
        Ok(edges)
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut edges =
            merged_edges(&shadow, self.stack.base.edges_in(id, kinds)?, self.stack.overlay.edges_in(id, kinds)?);
        edges.sort_by(|a, b| by_kind_then(a, b, &a.source, &b.source));
        Ok(edges)
    }

    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut edges = merged_edges(
            &shadow,
            self.stack.base.edges_out_of(ids, kinds)?,
            self.stack.overlay.edges_out_of(ids, kinds)?,
        );
        edges.sort_by(|a, b| (&a.source, a.kind.as_str()).cmp(&(&b.source, b.kind.as_str())));
        Ok(edges)
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut edges =
            merged_edges(&shadow, self.stack.base.edges_into(ids, kinds)?, self.stack.overlay.edges_into(ids, kinds)?);
        edges.sort_by(|a, b| (&a.target, a.kind.as_str()).cmp(&(&b.target, b.kind.as_str())));
        Ok(edges)
    }

    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        Ok(merged_edges(&shadow, self.stack.base.edges_of_kind(kinds)?, self.stack.overlay.edges_of_kind(kinds)?))
    }
}

/// `edges_out`'s and `edges_in`'s order: kind, the other endpoint, line, column, as stored (kind as text, an absent
/// coordinate as `ABSENT_COORDINATE`).
fn by_kind_then(a: &Edge, b: &Edge, a_end: &str, b_end: &str) -> Ordering {
    let coordinate = |value: Option<u32>| value.map_or(ABSENT_COORDINATE, i64::from);
    (a.kind.as_str(), a_end, coordinate(a.line), coordinate(a.column)).cmp(&(
        b.kind.as_str(),
        b_end,
        coordinate(b.line),
        coordinate(b.column),
    ))
}

/// Writes do not check the pin (`write_shadow`).
impl EdgeWrites for LayeredStore {
    /// The keys deleted from the merged view in one overlay transaction (`delete_merged_edges`): overlay rows
    /// deleted, visible base edges hidden by `edge_overrides`. Returns the merged edges that went.
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, GraphError> {
        let shadow = self.stack.write_shadow()?;
        Ok(store_handle::database(&self.stack.overlay)
            .write_transaction(|rows| delete_merged_edges(rows, &*self.stack.base, &shadow, keys))?)
    }

    /// The merged watermark: the overlay's own highest edge id as a layered id, `encode(depth, local)`. It is above
    /// every id the base hands out and below every overlay edge written later, so a rebind that counts the merged
    /// resolution edges up to it (`resolution_edges_by_target_name`) counts the edges one index's watermark counts
    /// (server spec rule 11). An overlay with no edges answers `encode(depth, 0)`.
    fn max_edge_id(&self) -> Result<i64, GraphError> {
        Ok(encode(self.stack.depth, self.stack.overlay.max_edge_id()?))
    }
}

impl LayeredStore {
    /// What `Store::delete_edges_by_id` does on one index, done to the merged view: each layered id becomes the key
    /// of the edge it names (`layered_edge_keys`; an unknown or hidden id drops out), and the keys are deleted
    /// (`EdgeWrites::delete_edges_by_key`: an overlay row deleted, a visible base edge hidden). Returns the edges
    /// removed: an unknown id removes nothing, and a repeated id counts once. The base is never written.
    pub(crate) fn layered_delete_edges_by_id(&self, edge_ids: &[i64]) -> Result<usize, StoreError> {
        let keys = layered_edge_keys(&self.stack, &*self.stack.write_shadow()?, edge_ids)?;
        Ok(EdgeWrites::delete_edges_by_key(self, &keys)?)
    }
}

/// The merged view, after the pin check (`shadowed_reads`). The edge lists ask the base and the overlay the same
/// question and merge the answers (`merged_edges_with_ids`): base rows first, in the base's order, then the overlay's.
/// The lookups by id are `layered_edge_by_id` and `layered_reference_by_id`, which a write calls with `write_shadow`;
/// the node row ids are `merged_node_row_ids`.
impl LayeredRowIds for LayeredStore {
    fn edges_out_of_with_ids(&self, sources: &[&str]) -> Result<Vec<(i64, Edge)>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let base = self.stack.base.edges_out_of_with_ids(sources)?;
        Ok(merged_edges_with_ids(&shadow, self.stack.depth, base, self.stack.overlay.edges_out_of_with_ids(sources)?))
    }

    fn edges_into_with_ids(&self, targets: &[&str]) -> Result<Vec<(i64, Edge)>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let base = self.stack.base.edges_into_with_ids(targets)?;
        Ok(merged_edges_with_ids(&shadow, self.stack.depth, base, self.stack.overlay.edges_into_with_ids(targets)?))
    }

    fn edge_by_row_id(&self, id: i64) -> Result<Option<Edge>, GraphError> {
        Ok(layered_edge_by_id(&self.stack, &*self.stack.shadowed_reads()?, id)?)
    }

    fn reference_by_row_id(&self, id: i64) -> Result<Option<UnresolvedReference>, GraphError> {
        Ok(layered_reference_by_id(&self.stack, &*self.stack.shadowed_reads()?, id)?)
    }

    fn node_row_ids(&self, ids: &[&str]) -> Result<Vec<(i64, String)>, GraphError> {
        Ok(merged_node_row_ids(&self.stack, &*self.stack.shadowed_reads()?, ids)?)
    }
}
