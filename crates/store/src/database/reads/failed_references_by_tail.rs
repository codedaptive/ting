use persistence_kit::StoragePredicate;

use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::unresolved_reference_from_row;

impl Store {
    pub(in crate::database) fn failed_references_by_tail(
        &self,
        tails: &[&str],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let order = ascending("unresolved_refs", &["name_tail", "id"]);
        let failed = text_eq("unresolved_refs", "status", "failed");
        let mut references = Vec::new();
        for named in text_in_chunks("unresolved_refs", "name_tail", tails) {
            let predicate = StoragePredicate::And(vec![named, failed.clone()]);
            references.extend(query_mapped(
                self.rows().as_ref(),
                "unresolved_refs",
                Some(&predicate),
                &order,
                None,
                unresolved_reference_from_row,
            )?);
        }
        Ok(references)
    }
}
