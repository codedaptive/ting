//! `retryable_receiver_rows`: module-parked references through an ASCII receiver, under its own ceiling.

use std::collections::{BTreeMap, BTreeSet};

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use super::receiver_name::receiver_name;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;
use crate::row::sql_row;
use crate::row::SqlValue;

/// Each receiver's entire range, or none if it exceeds `ceiling`, independently of tail/member populations.
/// This is the fork's `[name + '.', name + '/')` range, with one extra row read to detect an over-ceiling key.
pub(in crate::database) fn retryable_receiver_rows(
    rows: &dyn RowStore,
    names: &[&str],
    ceiling: usize,
) -> Result<Vec<BTreeMap<String, SqlValue>>, StoreError> {
    let mut found = Vec::new();
    for name in names.iter().copied().collect::<BTreeSet<_>>() {
        if !receiver_name(name) {
            continue;
        }
        let reference_name = Column::new("unresolved_refs", "reference_name");
        let predicate = StoragePredicate::And(vec![
            text_eq("unresolved_refs", "status", "failed"),
            StoragePredicate::Eq(
                Column::new("unresolved_refs", "module_parked"),
                TypedValue::Int(1),
            ),
            StoragePredicate::Gte(reference_name.clone(), TypedValue::Text(format!("{name}."))),
            StoragePredicate::Lt(reference_name, TypedValue::Text(format!("{name}/"))),
        ]);
        let selected = rows
            .query_projected(
                "unresolved_refs",
                &["id"],
                Some(&predicate),
                &[],
                Some(ceiling.saturating_add(1)),
                None,
            )
            .map_err(StoreError::Kit)?;
        if selected.len() <= ceiling {
            for row in selected {
                found.push(sql_row(row).map_err(StoreError::Row)?);
            }
        }
    }
    Ok(found)
}
