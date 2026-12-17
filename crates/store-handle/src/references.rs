use crate::Store;
use graph_api::ReferenceReads;
use graph_api::SyncReads;
use shared_model::Node;
use shared_model::ReferenceKind;
use shared_model::UnresolvedReference;
use store_kit::StoreError;

impl Store {
    /// The `unresolved_refs` rows whose `from_node_id` is `node_id` and whose kind is any of `kinds`, pending and
    /// failed alike, each with its `row_id`, ordered by reference name, then row id (the per-node read resolve uses
    /// in place of the fork's name-keyed `getUnresolvedReferenceSourcesNamed`; seeks `idx_unresolved_from_name`). No
    /// kinds give no rows.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`ReferenceReads for LayeredStore`).
    pub fn references_from(
        &self,
        node_id: &str,
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceReads::references_from(layer, node_id, kinds)?);
        }
        store_resolve::references_from(self.db(), node_id, kinds)
    }

    /// `references_from` for each of `ids` at once: the `unresolved_refs` rows whose `from_node_id` is any of `ids`
    /// and whose kind is any of `kinds`, pending and failed alike, each with its `row_id`, ordered by node id,
    /// reference name, then row id. One query per `IN_CHUNK` distinct ids; `text_in_chunks` sorts the ids before
    /// chunking, so concatenating the chunks keeps that order. No ids or no kinds give no rows.
    pub fn references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        store_resolve::references_from_nodes(self.db(), ids, kinds)
    }

    /// At most `limit` pending references with a row id above `after`, in row id order, each with its `row_id`
    /// (the fork's keyset `getUnresolvedReferencesBatchAfter`; seeks the partial `idx_unresolved_pending_id`, which
    /// holds pending rows only). `prerequisites`: `None` for
    /// every kind, `Some(true)` for imports, extends and implements only, `Some(false)` for every other kind.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`ReferenceReads for LayeredStore`).
    pub fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceReads::pending_references_after(layer, after, limit, prerequisites)?);
        }
        store_resolve::pending_references_after(self.db(), after, limit, prerequisites)
    }

    /// The rows of `pending_references_after` restricted to `file_path IN files`: at most `limit` pending references
    /// with a row id above `after`, in row id order across every chunk of `files`, each with its `row_id`. Each
    /// chunk's query filters on status, file path and id; the planner seeks `idx_unresolved_file_path` per file, or
    /// `idx_unresolved_pending_id`, which can scan every pending row per chunk. No files give no rows; a repeated file
    /// name counts once.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(SyncReads::pending_references_in_files_after(layer, files, after, limit, prerequisites)?);
        }
        store_resolve::pending_references_in_files_after(self.db(), files, after, limit, prerequisites)
    }

    /// The failed references `failed_references_by_tail` answers for `tails`, in its order (name tail, then row id),
    /// each paired with its stored from-node; a reference whose from-node is not stored is left out (the fork's
    /// `failedRefsNamed`, an inner join of `unresolved_refs` on `nodes`; the fork has no ORDER BY, its caller sorts).
    /// One `nodes_by_ids` for the from-nodes. No tails give no rows.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`ReferenceReads for LayeredStore`).
    pub fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceReads::failed_references_named(layer, tails)?);
        }
        store_resolve::failed_references_named(self.db(), tails)
    }

    /// The failed references `failed_references_by_full_name` answers for `names` (exact `reference_name`, any kind),
    /// in its order (reference name, then row id), each paired with its stored from-node; a reference whose from-node
    /// is not stored is left out. One `nodes_by_ids` for the from-nodes. No names give no rows.
    ///
    /// It exists beside the tail-keyed `failed_references_named` because a tail does not single out every name: an
    /// ObjC selector such as `doThing:with:` is parked under the empty tail, and a dotted path such as `pkgs.foo.bar`
    /// shares its tail with every other path that ends the same way.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`LayeredStore::layered_failed_references_with_full_name`).
    pub fn failed_references_with_full_name(
        &self,
        names: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.layered_failed_references_with_full_name(names);
        }
        store_resolve::failed_references_with_full_name(self.db(), names)
    }

    /// The `unresolved_refs` rows with status `failed` whose `from_node_id` is any of `ids` and whose kind is any of
    /// `kinds`, each with its `row_id`, ordered by node id, then row id (the fork's `externalConformances` fixes the
    /// kinds to implements and extends, store.ts:134; this method takes them as `kinds`). One query per `IN_CHUNK`
    /// distinct ids; `text_in_chunks` sorts the ids before chunking, so concatenating the chunks keeps that order. No
    /// ids or no kinds give no rows.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`ReferenceReads for LayeredStore`).
    pub fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceReads::failed_references_from_nodes(layer, ids, kinds)?);
        }
        store_resolve::failed_references_from_nodes(self.db(), ids, kinds)
    }
}
