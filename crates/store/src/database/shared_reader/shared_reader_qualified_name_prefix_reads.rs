use ::shared::Node;

use crate::QualifiedNamePrefixReads;
use crate::database::base::store_error::StoreError;
use super::shared_reader::SharedReader;

impl QualifiedNamePrefixReads for SharedReader {
    fn nodes_by_qualified_name_prefix(&self, prefix: &str) -> Result<Vec<Node>, StoreError> {
        self.pick().nodes_by_qualified_name_prefix(prefix)
    }
}
