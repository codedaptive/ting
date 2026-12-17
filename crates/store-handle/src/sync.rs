use crate::Store;
use graph_api::MetadataWrites;
use graph_api::SyncReads;
use graph_api::SynthesisWrites;
use graph_data::GraphError;
use graph_data::SynthesisReplaceReport;
use shared_model::Edge;
use shared_model::UnresolvedReference;
use store_kit::StoreError;

impl Store {
    /// The value of `key`, or `None` when it was never set (the fork's `getMetadata`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(SyncReads::metadata(layer, key)?);
        }
        store_reads::metadata(self.db(), key)
    }

    /// Set `key` to `value`, stamped `updated_at` (milliseconds since the epoch, the caller's clock), replacing any
    /// earlier value (the fork's `setMetadata`). It is its own commit and moves neither revision; to set metadata in
    /// the same transaction as a batch's rows, use `Store::write_batch_with_metadata`.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base, and refuses `BASE_CONTENT_REVISION_KEY` with
    /// `StoreError::PinBySetMetadata` (`MetadataWrites for LayeredStore`); a store with no layer writes that key.
    pub fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(MetadataWrites::set_metadata(layer, key, value, updated_at)?);
        }
        store_writes::set_metadata(self.db(), key, value, updated_at)
    }

    /// True when a synthesized edge (`is_synthesized`) has its source or its target among the nodes of `path`, or
    /// was registered in `path`: its metadata's `registeredAt` is a string `s` with `"{path}:" <= s < "{path};"`
    /// in byte order, so `src/wire.rs:12` matches `src/wire.rs` and `src/wire.rsx:3` does not. A `registeredAt`
    /// that is not a string never matches. The fork's `hasSynthesizedEdgesTouchingFile` (fork 4fdda779,
    /// `src/db/queries.ts`), which a sync asks before a file's rows are replaced or deleted.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(SyncReads::has_synthesized_edges_touching_file(layer, path)?);
        }
        store_synthesis::has_synthesized_edges_touching_file(self.db(), path)
    }

    /// Replace the synthesized edges with `edges` and the recorded synthesis inputs with `input_files`, in one write
    /// transaction (`Database::write_transaction`: `BEGIN IMMEDIATE`, and `Store::revision` moves on), as the fork's
    /// `SynthesisStage.publish` does: delete every edge whose metadata `is_synthesized`; insert `edges`, an edge
    /// already stored kept and counted as a duplicate (`INSERT OR IGNORE`); then rewrite `synthesis_inputs` with the
    /// distinct `input_files` that are rows of `files`, since a path the index does not hold as a file (a package
    /// directory) would break the table's foreign key (fork #2565). Any error rolls all of it back and is returned;
    /// a reader is refused with `StoreError::ReadOnly`.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`SynthesisWrites for LayeredStore`).
    pub fn replace_synthesized_edges(
        &self,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(SynthesisWrites::replace_synthesized_edges(layer, edges, input_files)?);
        }
        store_synthesis::replace_synthesized_edges(self.db(), edges, input_files)
    }

    /// True when `synthesis_inputs` holds `path`: the last `Store::replace_synthesized_edges` named it among its
    /// inputs and the file is still indexed (the fork's `wasSynthesisInput`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(SyncReads::was_synthesis_input(layer, path)?);
        }
        store_synthesis::was_synthesis_input(self.db(), path)
    }
}

/// Each method calls the inherent method of the same name.
impl SyncReads for Store {
    fn metadata(&self, key: &str) -> Result<Option<String>, GraphError> {
        Ok(Store::metadata(self, key)?)
    }

    fn distinct_node_names(&self) -> Result<Vec<String>, GraphError> {
        Ok(Store::distinct_node_names(self)?)
    }

    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, GraphError> {
        Ok(Store::pending_references_in_files_after(self, files, after, limit, prerequisites)?)
    }

    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, GraphError> {
        Ok(Store::has_synthesized_edges_touching_file(self, path)?)
    }

    fn was_synthesis_input(&self, path: &str) -> Result<bool, GraphError> {
        Ok(Store::was_synthesis_input(self, path)?)
    }
}

/// The method calls the inherent method of the same name.
impl MetadataWrites for Store {
    fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), GraphError> {
        Ok(Store::set_metadata(self, key, value, updated_at)?)
    }
}

/// The method calls the inherent method of the same name.
impl SynthesisWrites for Store {
    fn replace_synthesized_edges(
        &self,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, GraphError> {
        Ok(Store::replace_synthesized_edges(self, edges, input_files)?)
    }
}
