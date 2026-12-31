use ::shared::{ReferenceKind, UnresolvedReference};
use crate::database::base::store_error::StoreError;
use crate::database::overlay::base_references_from_nodes::BaseReferencesFromNodes;
use super::shared_reader::SharedReader;

impl BaseReferencesFromNodes for SharedReader {
    fn references_from_nodes_base(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().references_from_nodes_base(ids, kinds)
    }
}
