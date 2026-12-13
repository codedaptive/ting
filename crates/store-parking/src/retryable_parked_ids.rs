//! `retryable_parked_ids`: fork retry eligibility across tail, whole-name, member and receiver lookups.

use crate::retryable_receiver_rows;
use persistence_kit::Column;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use store_kit::StoreError;
use store_query::projected;
use store_query::text_column;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::RowError;
use store_row::SqlValue;

/// Select failed row ids without updates. All three populations are frozen before selection: non-module tail
/// and member lookups share their sum, whole-name has its own count, and module tails use only their own count.
/// The Kit has no GROUP BY: bounded IN queries project matching keys and ids, then group them in Rust.
pub fn retryable_parked_ids(
    rows: &dyn RowStore,
    names: &[&str],
    per_name_ceiling: usize,
    per_module_ceiling: usize,
) -> Result<BTreeSet<i64>, StoreError> {
    let failed = text_eq("unresolved_refs", "status", "failed");
    let module = StoragePredicate::And(vec![
        failed.clone(),
        StoragePredicate::Eq(Column::new("unresolved_refs", "module_parked"), TypedValue::Int(1)),
    ]);
    let lookups = [("name_tail", failed), ("reference_name", module.clone()), ("member_tail", module)];
    let mut groups: [BTreeMap<String, Vec<i64>>; 3] = Default::default();
    for (lookup, (column, scope)) in lookups.iter().enumerate() {
        for keys in text_in_chunks("unresolved_refs", column, names) {
            let predicate = StoragePredicate::And(vec![scope.clone(), keys]);
            for row in projected(rows, "unresolved_refs", &["id", "reference_name", column], &predicate)? {
                // An undotted module binding participates only in the whole-name pass, not member population.
                if lookup == 2 && !text_column(&row, "reference_name")?.contains('.') {
                    continue;
                }
                let key = text_column(&row, column)?.to_owned();
                groups[lookup].entry(key).or_default().push(row_id(&row)?);
            }
        }
    }
    let mut ids = BTreeSet::new();
    for (lookup, by_key) in groups.iter().enumerate() {
        for (key, candidates) in by_key {
            let module_tail = lookup == 0 && key.starts_with("module:");
            let population = if lookup == 1 || module_tail {
                candidates.len()
            } else {
                groups[0].get(key).map_or(0, Vec::len).saturating_add(groups[2].get(key).map_or(0, Vec::len))
            };
            let ceiling = if module_tail { per_module_ceiling } else { per_name_ceiling };
            if population <= ceiling {
                ids.extend(candidates);
            }
        }
    }
    // Receiver ranges have their own ceiling, unaffected by any tail/member population above.
    for row in retryable_receiver_rows(rows, names, per_name_ceiling)? {
        ids.insert(row_id(&row)?);
    }
    Ok(ids)
}

/// A selected row's identifier, required to update exactly that row and deduplicate overlapping passes.
fn row_id(row: &BTreeMap<String, SqlValue>) -> Result<i64, StoreError> {
    match row.get("id") {
        Some(SqlValue::Integer(id)) => Ok(*id),
        found => Err(StoreError::Row(RowError::WrongType {
            column: "id",
            expected: "integer",
            found: found.cloned().unwrap_or(SqlValue::Null),
        })),
    }
}
