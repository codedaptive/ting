use std::collections::BTreeSet;

use persistence_kit::{Column, RowStore, StoragePredicate};

use super::add_hidden_reference_causes::add_hidden_reference_causes;
use super::projected_copy_rows::projected_copy_rows;
use super::shadowed_reads::ShadowedReads;
use crate::layer_file::OverrideCause;
use crate::{ReferenceKey, StoreError};

pub(super) fn add_copy_causes<'a>(
    rows: &dyn RowStore,
    shadow: &ShadowedReads,
    predicate: &StoragePredicate,
    causes: impl Fn(i64, &ReferenceKey) -> Option<&'a BTreeSet<OverrideCause>>,
) -> Result<(), StoreError> {
    if shadow.reference_overrides.is_empty() {
        return Ok(());
    }
    let copies = StoragePredicate::And(vec![
        predicate.clone(),
        StoragePredicate::IsNotNull(Column::new("unresolved_refs", "copy_ordinal")),
    ]);
    for (id, key, _) in projected_copy_rows(rows, &copies)? {
        add_hidden_reference_causes(rows, shadow, &key, causes(id, &key))?;
    }
    Ok(())
}
