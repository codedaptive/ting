use crate::Store;
use graph_api::NodeReads;
use graph_api::SyncReads;
use graph_api::{TopLevelSignatureNodes, TopLevelSignatureReads};
use graph_data::GraphError;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use store_kit::StoreError;

impl Store {
    /// The node with id `id`, or `None` (the fork's `getNodeById`; the primary key).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`NodeReads for LayeredStore`).
    pub fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(NodeReads::node_by_id(layer, id)?);
        }
        store_reads::node_by_id(self.db(), id)
    }

    /// The stored nodes among `ids`, each once, in no particular order; an id with no node is left out (the fork's
    /// `getNodesByIds`). One query per `IN_CHUNK` ids.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`NodeReads
    /// for LayeredStore`).
    pub fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(NodeReads::nodes_by_ids(layer, ids)?);
        }
        store_reads::nodes_by_ids(self.db(), ids)
    }

    /// The nodes named exactly `name`, ordered by file, start line and id (the fork's `getNodesByName`; seeks
    /// `idx_nodes_name`).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`NodeReads for LayeredStore`).
    pub fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(NodeReads::nodes_by_name(layer, name)?);
        }
        store_reads::nodes_by_name(self.db(), name)
    }

    /// The nodes whose name equals `name` with ASCII letters lowered on both sides (the fork's `getNodesByLowerName`,
    /// whose SQLite `lower()` folds ASCII only). Seeks the store-written `name_lower` column; ordered by
    /// file, start line and id.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`NodeReads
    /// for LayeredStore`).
    pub fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(NodeReads::nodes_by_lower_name(layer, name)?);
        }
        store_reads::nodes_by_lower_name(self.db(), name)
    }

    /// The nodes whose qualified name is exactly `qualified_name`, ordered by file, start line and id (the fork's
    /// `getNodesByQualifiedNameExact`).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`NodeReads for LayeredStore`).
    pub fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(NodeReads::nodes_by_qualified_name(layer, qualified_name)?);
        }
        store_reads::nodes_by_qualified_name(self.db(), qualified_name)
    }

    /// Every node of `kind`, ordered by file, start line and id, ascending and byte-wise, with no limit (the fork's
    /// `getNodesByKind`; seeks `idx_nodes_kind`, which already holds that order).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`NodeReads for LayeredStore`).
    pub fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(NodeReads::nodes_by_kind(layer, kind)?);
        }
        store_reads::nodes_by_kind(self.db(), kind)
    }

    /// The nodes of the file at `file_path`, ordered by start line and id (the fork's `getNodesByFile`).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`NodeReads for LayeredStore`).
    pub fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(NodeReads::nodes_by_file(layer, file_path)?);
        }
        store_reads::nodes_by_file(self.db(), file_path)
    }

    /// At most `limit` nodes whose name starts with `prefix`, ordered by name: a range on `idx_nodes_name`
    /// (`name >= prefix AND name < prefix + U+FFFF`), case-sensitive, as the fork's `getNodesByNamePrefix`. Never
    /// `LIKE`, which is case-insensitive and reads `_` in a name as a wildcard.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`NodeReads
    /// for LayeredStore`).
    pub fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(NodeReads::nodes_by_name_prefix(layer, prefix, limit)?);
        }
        store_reads::nodes_by_name_prefix(self.db(), prefix, limit)
    }

    /// Every distinct node name, each once, in ascending byte order. It reads only the `name` column, in one query
    /// ordered by name, so SQLite walks the covering index `idx_nodes_name` and repeats arrive adjacent for `dedup`.
    /// Callers that need a set build one from it.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(SyncReads::distinct_node_names(layer)?);
        }
        store_reads::distinct_node_names(self.db())
    }
}

/// Queries `nodes` by kind and language in kind, file path, start line, id order, then keeps the top-level rows
/// (`qualified_name == name`) whose signature contains one of `names`. On an overlay write handle
/// (`LayeredStore::into_store`) it answers the stack's merged view.
impl TopLevelSignatureNodes for Store {
    fn top_level_signature_nodes(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<Node>, GraphError> {
        if let Some(layer) = self.layer() {
            return TopLevelSignatureNodes::top_level_signature_nodes(layer, kinds, languages, names);
        }
        Ok(store_reads::top_level_signature_nodes(self.db(), kinds, languages, names)?)
    }
}

/// The signatures of the nodes `TopLevelSignatureNodes for Store` answers, in its order.
impl TopLevelSignatureReads for Store {
    fn top_level_signatures_mentioning(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>, GraphError> {
        let nodes = self.top_level_signature_nodes(kinds, languages, names)?;
        Ok(nodes.into_iter().filter_map(|node| node.signature).collect())
    }
}
