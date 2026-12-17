use crate::Store;
use graph_api::EdgeWrites;
use graph_api::ReferenceReads;
use graph_api::ReferenceWrites;
use graph_data::EdgeKey;
use graph_data::GraphError;
use graph_data::ReferenceKey;
use shared_model::Language;
use shared_model::Node;
use shared_model::ReferenceKind;
use shared_model::UnresolvedReference;
use std::collections::BTreeSet;

/// Each method calls the inherent method of the same name.
impl ReferenceReads for Store {
    fn references_from(&self, node_id: &str, kinds: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, GraphError> {
        Ok(Store::references_from(self, node_id, kinds)?)
    }

    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, GraphError> {
        Ok(Store::pending_references_after(self, after, limit, prerequisites)?)
    }

    fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, GraphError> {
        Ok(Store::failed_references_named(self, tails)?)
    }

    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, GraphError> {
        Ok(Store::failed_references_from_nodes(self, ids, kinds)?)
    }
}

/// Each method calls the inherent method of the same name.
impl ReferenceWrites for Store {
    fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, GraphError> {
        Ok(Store::park_references_by_key(self, keys)?)
    }

    fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, GraphError> {
        Ok(Store::delete_references_by_key(self, keys)?)
    }

    fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, GraphError> {
        Ok(Store::requeue_parked_references(self, names)?)
    }

    fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>), GraphError> {
        Ok(Store::requeue_parked_references_by_language(self, language, segments)?)
    }

    fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, GraphError> {
        Ok(Store::requeue_retryable_parked_references(self, names, per_name_ceiling, per_module_ceiling)?)
    }

    fn replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
    ) -> Result<usize, GraphError> {
        Ok(Store::replace_edges_by_key_with_references(self, edge_keys, references)?)
    }
}

/// Each method calls the inherent method of the same name.
impl EdgeWrites for Store {
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, GraphError> {
        Ok(Store::delete_edges_by_key(self, keys)?)
    }

    fn max_edge_id(&self) -> Result<i64, GraphError> {
        Ok(Store::max_edge_id(self)?)
    }
}
