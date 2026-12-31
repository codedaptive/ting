use ::shared::Node;

use crate::database::base::store_error::StoreError;

pub trait QualifiedNamePrefixReads {
    fn nodes_by_qualified_name_prefix(&self, prefix: &str) -> Result<Vec<Node>, StoreError>;
}
