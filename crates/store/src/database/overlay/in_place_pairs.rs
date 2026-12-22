use std::collections::HashMap;

use persistence_kit::RowStore;

use super::in_place_references::in_place_references;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::writes::reference_key_rows::reference_key_rows;

pub(in crate::database) fn in_place_pairs(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    key: &ReferenceKey,
    groups: &mut HashMap<ReferenceKey, Vec<Option<i64>>>,
) -> Result<Vec<(i64, i64)>, StoreError> {
    in_place_references(rows, base, shadow, &reference_key_rows(key), |_| true, groups)
}
