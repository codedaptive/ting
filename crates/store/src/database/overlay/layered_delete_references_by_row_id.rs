use super::layered_store::LayeredStore;
use super::overlay_reference_ids::overlay_reference_ids;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_reference_rows::delete_reference_rows;

impl LayeredStore {
    pub(in crate::database) fn layered_delete_references_by_row_id(&self, row_ids: &[i64]) -> Result<usize, StoreError> {
        self.write_patching_shadow_exact(Default::default(), Default::default(), |rows, shadow| {
            let (locals, copies) = overlay_reference_ids(self, rows, shadow, row_ids)?;
            let ids: Vec<i64> = row_ids.iter().filter_map(|id| locals.get(id).copied()).collect();
            Ok((delete_reference_rows(rows, &ids)?, (ids, Some(copies))))
        })
    }
}
