use ::shared::{Node, NodeKind};

use crate::database::base::store_error::StoreError;
use crate::database::explore::{NameSubstringMatch, NameSubstringOptions};

pub trait NodeReads {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError>;
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError>;

    fn nodes_by_language_and_kind(
        &self,
        language: ::shared::Language,
        kind: NodeKind,
    ) -> Result<Vec<Node>, StoreError> {
        let mut nodes = self.nodes_by_kind(kind)?;
        nodes.retain(|node| node.language == language);
        nodes.sort_by(|a, b| {
            (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id))
        });
        Ok(nodes)
    }

    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError>;
}
