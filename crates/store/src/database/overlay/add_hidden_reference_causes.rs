use std::collections::BTreeSet;

use persistence_kit::RowStore;

use super::hide_base_reference::hide_base_reference;
use super::shadowed_reads::ShadowedReads;
use crate::layer_file::OverrideCause;
use crate::{ReferenceKey, StoreError};

pub(super) fn add_hidden_reference_causes(
    rows: &dyn RowStore,
    shadow: &ShadowedReads,
    key: &ReferenceKey,
    causes: Option<&BTreeSet<OverrideCause>>,
) -> Result<(), StoreError> {
    if let Some(added) = causes.filter(|set| !set.is_empty() && shadow.reference_overrides.contains(key)) {
        hide_base_reference(rows, key, added)?;
    }
    Ok(())
}
