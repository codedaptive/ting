use std::collections::BTreeSet;

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use super::add_hidden_reference_causes::add_hidden_reference_causes;
use super::shadowed_reads::ShadowedReads;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::layer_file::OverrideCause;
use crate::row::unresolved_reference_from_row;
use crate::{ReferenceKey, StoreError};

pub(super) fn add_named_copy_causes(
    rows: &dyn RowStore,
    shadow: &ShadowedReads,
    predicate: &StoragePredicate,
) -> Result<(), StoreError> {
    if shadow.reference_overrides.is_empty() {
        return Ok(());
    }
    let copies = StoragePredicate::And(vec![
        predicate.clone(),
        StoragePredicate::Gte(Column::new("unresolved_refs", "copy_ordinal"), TypedValue::Int(0)),
    ]);
    let columns = ["from_node_id", "reference_name", "reference_kind", "line", "col", "name_tail"];
    for row in projected(rows, "unresolved_refs", &columns, &copies)? {
        let reference = unresolved_reference_from_row(&row).map_err(StoreError::Row)?;
        let causes = BTreeSet::from([OverrideCause::Name(text_column(&row, "name_tail")?.to_owned())]);
        add_hidden_reference_causes(rows, shadow, &ReferenceKey::from(&reference), Some(&causes))?;
    }
    Ok(())
}
