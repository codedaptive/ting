use crate::Store;
use graph_api::EdgeReads;
use graph_api::EdgeWrites;
use graph_data::EdgeKey;
use shared_model::Edge;
use shared_model::EdgeKind;
use store_kit::StoreError;
use store_types::ImportInto;

impl Store {
    /// The edges whose `target` is `id`, of any of `kinds` (every kind when empty), ordered by kind, source, line and
    /// column (the fork's `getIncomingEdges`). An absent line or column sorts first, as the fork's NULL does.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`EdgeReads for LayeredStore`).
    pub fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(EdgeReads::edges_in(layer, id, kinds)?);
        }
        store_reads::edges_in(self.db(), id, kinds)
    }

    /// The edges whose `target` is any of `ids`, of any of `kinds` (every kind when empty), ordered by target id,
    /// then kind, then `edges.id` (insertion order), text compared byte-wise (the fork's `getIncomingEdgesTo`).
    /// The fork's query has no `ORDER BY`; this is the order its plan walks through `idx_edges_target_kind`, made
    /// explicit. One query per `IN_CHUNK` ids: the batched step a traversal takes per level; `text_in_chunks`
    /// sorts and dedups the ids byte-wise before chunking, so the chunks' results concatenated keep the order.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`EdgeReads
    /// for LayeredStore`).
    pub fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(EdgeReads::edges_into(layer, ids, kinds)?);
        }
        store_reads::edges_into(self.db(), ids, kinds)
    }

    /// The edges whose `source` is `id`, of any of `kinds` (every kind when empty), ordered by kind, target, line and
    /// column (the fork's `getOutgoingEdges`). An absent line or column sorts first, as the fork's NULL does.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`EdgeReads for LayeredStore`).
    pub fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(EdgeReads::edges_out(layer, id, kinds)?);
        }
        store_reads::edges_out(self.db(), id, kinds)
    }

    /// The edges whose `source` is any of `ids`, of any of `kinds` (every kind when empty), ordered by source id,
    /// then kind, then `edges.id` (insertion order), text compared byte-wise (the fork's `getOutgoingEdgesFrom`).
    /// The fork's query has no `ORDER BY` and walks its `(source, kind)` index in this order; here the plan seeks
    /// the unique constraint's index on `source` and the `ORDER BY` sets the order. One query per `IN_CHUNK` ids:
    /// the batched step a traversal takes per level; `text_in_chunks` sorts and dedups the ids byte-wise before
    /// chunking, so the chunks' results concatenated keep the order.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`EdgeReads
    /// for LayeredStore`).
    pub fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(EdgeReads::edges_out_of(layer, ids, kinds)?);
        }
        store_reads::edges_out_of(self.db(), ids, kinds)
    }

    /// The edges of any of `kinds` (every kind when empty), in row (`edges.id`) order: the whole-graph scan the
    /// fork's suspects query makes, which sets no order.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`EdgeReads
    /// for LayeredStore`).
    pub fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(EdgeReads::edges_of_kind(layer, kinds)?);
        }
        store_reads::edges_of_kind(self.db(), kinds)
    }

    /// Each `imports` edge into `target_id` whose stored source is outside `except_file` (the fork's
    /// `getImportsInto`). The target need not exist. No provenance filter or deduplication is applied, and order
    /// is unspecified. `ref_name` keeps only SQL TEXT, including JSON text for objects and arrays.
    pub fn imports_into(&self, target_id: &str, except_file: &str) -> Result<Vec<ImportInto>, StoreError> {
        store_reads::imports_into(self.db(), target_id, except_file)
    }

    /// The largest stored edge id, or 0 when no edges remain (the fork's `getMaxEdgeId`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the merged watermark (`EdgeWrites for
    /// LayeredStore`): a layered id in the space the handle's resolution-edge reads hand out.
    pub fn max_edge_id(&self) -> Result<i64, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(EdgeWrites::max_edge_id(layer)?);
        }
        store_reads::max_edge_id(self.db())
    }

    /// Delete the edges whose row id (`ResolutionEdge::edge_id`) is in `edge_ids`, in one transaction (the fork's
    /// `deleteEdgesByIds`, the rebind's half of a re-resolution; `delete_edge_rows`). Returns the rows removed: an
    /// unknown id removes nothing, and a repeated id counts once. A rebind that puts each edge back as its
    /// reference uses `replace_edges_with_references`, which does both in one transaction.
    /// On an overlay write handle (`LayeredStore::into_store`) the ids are the layered ids the handle's reads hand
    /// out, and it does the same to the merged view, by the edges' keys, writing the overlay only
    /// (`LayeredStore::layered_delete_edges_by_id`).
    pub fn delete_edges_by_id(&self, edge_ids: &[i64]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.layered_delete_edges_by_id(edge_ids);
        }
        store_writes::delete_edges_by_id(self.db(), edge_ids)
    }

    /// Delete the `edges` row each of `keys` names, in one transaction; the key-named twin of `delete_edges_by_id`.
    /// Returns the number of rows removed: an unknown key removes nothing, and a repeated key counts once.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`EdgeWrites for LayeredStore`).
    pub fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(EdgeWrites::delete_edges_by_key(layer, keys)?);
        }
        store_writes::delete_edges_by_key(self.db(), keys)
    }
}
