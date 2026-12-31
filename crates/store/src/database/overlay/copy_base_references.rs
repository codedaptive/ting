use std::collections::BTreeSet;

use persistence_kit::RowStore;
use ::shared::UnresolvedReference;

use super::copy_base_rows::copy_base_rows;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::writes::parked_values::parked_values;
use crate::layer_file::OverrideCause;

pub(in crate::database) fn copy_base_references(
    rows: &dyn RowStore,
    references: &[UnresolvedReference],
    parked: impl Fn(&UnresolvedReference) -> bool,
    causes: impl Fn(&ReferenceKey) -> BTreeSet<OverrideCause>,
) -> Result<usize, StoreError> {
    copy_base_rows(
        rows,
        references,
        |r| parked(r).then(|| parked_values(&r.reference_name, r.reference_kind)),
        causes,
    )
}
