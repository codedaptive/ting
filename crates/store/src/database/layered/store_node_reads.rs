use ::shared::{Language, Node, NodeKind};
use persistence_kit::StoragePredicate;

use super::node_reads::NodeReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::explore::{NameSubstringMatch, NameSubstringOptions};
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::node_from_row;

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
        language: Language,
        kind: NodeKind,
    ) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return NodeReads::nodes_by_language_and_kind(layer, language, kind);
        }
        let predicate = StoragePredicate::And(vec![
            text_eq("nodes", "language", language.as_str()),
            text_eq("nodes", "kind", kind.as_str()),
        ]);
        let order = ascending("nodes", &["file_path", "start_line", "id"]);
        query_mapped(
            self.rows().as_ref(),
            "nodes",
            Some(&predicate),
            &order,
            None,
            node_from_row,
        )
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
