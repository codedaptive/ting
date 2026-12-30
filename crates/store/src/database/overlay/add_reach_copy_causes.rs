use std::collections::BTreeSet;

use persistence_kit::{RowStore, StoragePredicate};

use super::add_copy_causes::add_copy_causes;
use super::shadowed_reads::ShadowedReads;
use crate::layer_file::OverrideCause;
use crate::StoreError;

pub(super) fn add_reach_copy_causes(
    rows: &dyn RowStore,
    shadow: &ShadowedReads,
    predicate: &StoragePredicate,
    reach: &BTreeSet<OverrideCause>,
) -> Result<(), StoreError> {
    if reach.is_empty() {
        return Ok(());
    }
    add_copy_causes(rows, shadow, predicate, |_, _| Some(reach))
}
