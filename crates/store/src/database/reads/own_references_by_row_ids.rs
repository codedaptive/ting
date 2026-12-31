use ::shared::UnresolvedReference;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::database::writes::reference_ids_in::reference_ids_in;
use crate::row::unresolved_reference_from_row;

impl Store {
    pub(in crate::database) fn own_references_by_row_ids(
        &self,
        ids: &[i64],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let rows = self.rows();
        let mut out = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(IN_CHUNK) {
            out.extend(query_mapped(
                rows.as_ref(),
                "unresolved_refs",
                Some(&reference_ids_in(chunk)),
                &[],
                None,
                unresolved_reference_from_row,
            )?);
        }
        Ok(out)
    }
}
