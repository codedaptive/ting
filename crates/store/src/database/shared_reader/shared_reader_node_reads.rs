use ::shared::{Node, NodeKind};
use crate::NodeReads;
use crate::database::base::store_error::StoreError;
use crate::database::explore::{NameSubstringMatch, NameSubstringOptions};
use super::shared_reader::SharedReader;

impl NodeReads for SharedReader {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> {
        self.pick().node_by_id(id)
    }

    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        self.pick().nodes_by_ids(ids)
    }

    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError> {
        self.pick().nodes_by_file(file_path)
    }

    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        self.pick().nodes_by_name(name)
    }

    fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError> {
        self.pick().nodes_by_qualified_name(qualified_name)
    }

    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        self.pick().nodes_by_lower_name(name)
    }

    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        self.pick().nodes_by_kind(kind)
    }

    fn nodes_by_language_and_kind(
        &self,
        language: ::shared::Language,
        kind: NodeKind,
    ) -> Result<Vec<Node>, StoreError> {
        self.pick().nodes_by_language_and_kind(language, kind)
    }

    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError> {
        self.pick().nodes_by_name_prefix(prefix, limit)
    }

    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        self.pick().nodes_by_name_substring(substring, options)
    }
}
