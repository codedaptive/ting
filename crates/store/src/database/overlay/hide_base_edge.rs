use persistence_kit::RowStore;

use super::override_rows::OverrideRows;
use crate::{EdgeKey, StoreError};

pub(in crate::database) fn hide_base_edge(rows: &dyn RowStore, key: &EdgeKey) -> Result<bool, StoreError> {
    OverrideRows::edge(key).hide(rows)
}
