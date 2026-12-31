use std::collections::BTreeSet;

use persistence_kit::RowStore;

use super::hide_for_causes::hide_for_causes;
use super::override_rows::OverrideRows;
use crate::layer_file::OverrideCause;
use crate::{EdgeKey, StoreError};

pub(in crate::database) fn hide_base_edge(
    rows: &dyn RowStore,
    key: &EdgeKey,
    causes: &BTreeSet<OverrideCause>,
) -> Result<bool, StoreError> {
    hide_for_causes(rows, || OverrideRows::edge(key), causes, || format!("{key:?}"))
}
