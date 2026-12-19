use persistence_kit::RowStore;
use ::shared::UnresolvedReference;

use super::copy_base_rows::copy_base_rows;
use crate::database::base::store_error::StoreError;
use crate::database::writes::parked_values::parked_values;

pub(in crate::database) fn copy_base_references(
    rows: &dyn RowStore,
    references: &[UnresolvedReference],
    parked: impl Fn(&UnresolvedReference) -> bool,
) -> Result<usize, StoreError> {
    copy_base_rows(rows, references, |r| {
        parked(r).then(|| parked_values(&r.reference_name, r.reference_kind))
    })
}
