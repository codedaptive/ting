use std::collections::BTreeSet;

use persistence_kit::RowStore;

use super::hide_for_causes::hide_for_causes;
use super::override_rows::OverrideRows;
use crate::layer_file::OverrideCause;
use crate::{ReferenceKey, StoreError};

pub(in crate::database) fn hide_base_reference(
    rows: &dyn RowStore,
    key: &ReferenceKey,
    causes: &BTreeSet<OverrideCause>,
) -> Result<bool, StoreError> {
    hide_for_causes(rows, || OverrideRows::reference(key), causes, || format!("{key:?}"))
}
