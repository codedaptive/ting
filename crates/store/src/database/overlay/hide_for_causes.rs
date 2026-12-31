use std::collections::BTreeSet;

use persistence_kit::RowStore;

use super::override_rows::OverrideRows;
use crate::layer_file::OverrideCause;
use crate::StoreError;

pub(super) fn hide_for_causes(
    rows: &dyn RowStore,
    entry: impl Fn() -> OverrideRows,
    causes: &BTreeSet<OverrideCause>,
    key: impl FnOnce() -> String,
) -> Result<bool, StoreError> {
    if causes.is_empty() {
        return Err(StoreError::HideWithoutCause { key: key() });
    }
    let mut hid = false;
    for cause in causes {
        hid |= entry().hide_for(rows, cause)?;
    }
    Ok(hid)
}
