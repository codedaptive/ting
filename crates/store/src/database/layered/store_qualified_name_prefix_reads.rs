use ::shared::Node;

use super::qualified_name_prefix_reads::QualifiedNamePrefixReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl QualifiedNamePrefixReads for Store {
    fn nodes_by_qualified_name_prefix(&self, prefix: &str) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_qualified_name_prefix(self, prefix)
    }
}
