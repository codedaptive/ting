use std::collections::BTreeSet;

use super::absent_own_rows::absent_own_rows;
use ::store::StoreError;

pub(super) fn left_out_returning(
    left_out_missing: &BTreeSet<String>,
    has_row: &mut dyn FnMut(&str) -> Result<bool, StoreError>,
    changed_since_parent: &mut dyn FnMut() -> Option<BTreeSet<String>>,
) -> Result<Vec<String>, StoreError> {
    let mut returning = absent_own_rows(left_out_missing, &|_| false, has_row)?;
    if returning.is_empty() {
        return Ok(returning);
    }
    let Some(changed) = changed_since_parent() else {
        return Ok(Vec::new());
    };
    returning.retain(|path| !changed.contains(path));
    Ok(returning)
}
