//! `retryable_receiver_rows`: module-parked references through an ASCII receiver, under its own ceiling.

use persistence_kit::Column;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use store_kit::StoreError;
use store_query::text_eq;
use store_row::sql_row;
use store_row::SqlValue;

/// Each receiver's entire range, or none if it exceeds `ceiling`, independently of tail/member populations.
/// This is the fork's `[name + '.', name + '/')` range, with one extra row read to detect an over-ceiling key.
pub fn retryable_receiver_rows(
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
            StoragePredicate::Eq(Column::new("unresolved_refs", "module_parked"), TypedValue::Int(1)),
            StoragePredicate::Gte(reference_name.clone(), TypedValue::Text(format!("{name}."))),
            StoragePredicate::Lt(reference_name, TypedValue::Text(format!("{name}/"))),
        ]);
        let selected = rows
            .query_projected("unresolved_refs", &["id"], Some(&predicate), &[], Some(ceiling.saturating_add(1)), None)
            .map_err(StoreError::Kit)?;
        if selected.len() <= ceiling {
            for row in selected {
                found.push(sql_row(row).map_err(StoreError::Row)?);
            }
        }
    }
    Ok(found)
}

/// The supplied JavaScript `/^[A-Za-z_$][\w$]*$/`: no Unicode word class, path, dot or module-key syntax.
fn receiver_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic() || b"_$".contains(&b))
        && bytes.all(|b| b.is_ascii_alphanumeric() || b"_$".contains(&b))
}
