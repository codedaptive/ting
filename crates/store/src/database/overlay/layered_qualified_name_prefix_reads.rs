use ::shared::Node;

use super::layered_node_reads::{by_file_line_id, visible};
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::QualifiedNamePrefixReads;

impl QualifiedNamePrefixReads for LayeredStore {
    fn nodes_by_qualified_name_prefix(&self, prefix: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(by_file_line_id(visible(
            &shadow,
            self.base.nodes_by_qualified_name_prefix(prefix)?,
            self.overlay.nodes_by_qualified_name_prefix(prefix)?,
        )))
    }
}
