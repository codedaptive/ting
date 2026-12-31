use ::shared::{ReferenceKind, UnresolvedReference};

use crate::database::base::store_error::StoreError;

pub trait BaseReferencesFromNodes {
    fn references_from_nodes_base(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError>;
}
