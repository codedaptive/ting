use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use super::overlay_reference_ids::overlay_reference_ids;
use super::overlay_references::overlay_references;
use crate::database::base::store_error::StoreError;
use crate::database::writes::park_reference_rows::park_reference_rows;

impl LayeredStore {
    pub(in crate::database) fn layered_park_references(&self, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
        self.write_patching_shadow_exact(Default::default(), Default::default(), |rows, shadow| {
            let ids: Vec<i64> = references.iter().filter_map(|reference| reference.row_id).collect();
            let (locals, copies) = overlay_reference_ids(self, rows, shadow, &ids)?;
            Ok((park_reference_rows(rows, &overlay_references(references, &locals))?, (Vec::new(), Some(copies))))
        })
    }
}
