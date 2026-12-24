use persistence_kit::RowStore;

use super::override_rows::OverrideRows;
use crate::{ReferenceKey, StoreError};

pub(in crate::database) fn hide_base_reference(rows: &dyn RowStore, key: &ReferenceKey) -> Result<bool, StoreError> {
    OverrideRows::reference(key).hide(rows)
}
