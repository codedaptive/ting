use ::shared::UnresolvedReference;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::unresolved_reference_from_row;

impl Store {
    pub(in crate::database) fn failed_references(&self) -> Result<Vec<UnresolvedReference>, StoreError> {
        query_mapped(
            self.rows().as_ref(),
            "unresolved_refs",
            Some(&text_eq("unresolved_refs", "status", "failed")),
            &ascending("unresolved_refs", &["id"]),
            None,
            unresolved_reference_from_row,
        )
    }
}
