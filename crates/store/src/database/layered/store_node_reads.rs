use ::shared::{Node, NodeKind};

use super::node_reads::NodeReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::explore::{NameSubstringMatch, NameSubstringOptions};

impl NodeReads for Store {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> {
        Store::node_by_id(self, id)
    }

    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_ids(self, ids)
    }

    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_file(self, file_path)
    }

    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_name(self, name)
    }

    fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_qualified_name(self, qualified_name)
    }

    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_lower_name(self, name)
    }

    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_kind(self, kind)
    }

    fn nodes_by_language_and_kind(
        &self,
        language: ::shared::Language,
        kind: NodeKind,
    ) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_language_and_kind(self, language, kind)
    }

    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_name_prefix(self, prefix, limit)
    }

    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        Store::nodes_by_name_substring(self, substring, options)
    }
}
