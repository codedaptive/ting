use ::shared::{Node, ReferenceKind, UnresolvedReference};
use crate::ReferenceReads;
use crate::database::base::store_error::StoreError;
use super::shared_reader::SharedReader;

impl ReferenceReads for SharedReader {
    fn references_from(
        &self,
        node_id: &str,
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().references_from(node_id, kinds)
    }

    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().pending_references_after(after, limit, prerequisites)
    }

    fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        self.pick().failed_references_named(tails)
    }

    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().failed_references_from_nodes(ids, kinds)
    }
}
