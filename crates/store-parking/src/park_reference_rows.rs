use persistence_kit::Column;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::ReferenceKind;
use shared_model::UnresolvedReference;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use store_kit::StoreError;
use store_query::IN_CHUNK;
use reference_data::reference_name_tail;

type ParkedValues = BTreeMap<String, TypedValue>;

/// Mark each of `references` failed by its `row_id` on `rows` (the caller's transaction): `status` becomes
/// `failed`, `name_tail` the reference's `reference_name_tail`, and `module_parked` 1 when that tail starts with
/// `module:`. A reference without a `row_id` is skipped. References sharing parked values (one tail) are updated
/// together, one `UPDATE ... WHERE id IN (...)` per tail per `IN_CHUNK` ids, tails in first-appearance order and
/// ids in input order, since each update call costs the store a pre-read. When a row id repeats, a later
/// reference must overwrite an earlier one, so each reference gets its own update by id, in input order.
/// Returns the number of rows the updates matched; a repeated row id counts twice.
/// `Store::park_references` and `Store::persist_resolve_batch` run it, on one index and, with overlay row ids, on an
/// overlay.
pub fn park_reference_rows(rows: &dyn RowStore, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
    let parked: Vec<(i64, ParkedValues)> = references
        .iter()
        .filter_map(|reference| {
            let row_id = reference.row_id?;
            Some((row_id, parked_values(&reference.reference_name, reference.reference_kind)))
        })
        .collect();
    let mut seen = HashSet::new();
    if parked.iter().all(|(row_id, _)| seen.insert(*row_id)) {
        park_by_tail(rows, parked)
    } else {
        park_each(rows, parked)
    }
}

/// One update per group of equal parked values per `IN_CHUNK` ids.
fn park_by_tail(rows: &dyn RowStore, parked: Vec<(i64, ParkedValues)>) -> Result<usize, StoreError> {
    let mut groups: Vec<(ParkedValues, Vec<i64>)> = Vec::new();
    let mut group_of: HashMap<ParkedValues, usize> = HashMap::new();
    for (row_id, values) in parked {
        let index = match group_of.get(&values) {
            Some(index) => *index,
            None => {
                group_of.insert(values.clone(), groups.len());
                groups.push((values, Vec::new()));
                groups.len() - 1
            }
        };
        groups[index].1.push(row_id);
    }
    let mut changed = 0;
    for (values, row_ids) in groups {
        for chunk in row_ids.chunks(IN_CHUNK) {
            changed +=
                rows.update("unresolved_refs", values.clone(), &reference_ids_in(chunk)).map_err(StoreError::Kit)?;
        }
    }
    Ok(changed)
}

/// One update by id per reference, in input order.
fn park_each(rows: &dyn RowStore, parked: Vec<(i64, ParkedValues)>) -> Result<usize, StoreError> {
    let mut changed = 0;
    for (row_id, values) in parked {
        let by_id = StoragePredicate::Eq(Column::new("unresolved_refs", "id"), TypedValue::Int(row_id));
        changed += rows.update("unresolved_refs", values, &by_id).map_err(StoreError::Kit)?;
    }
    Ok(changed)
}

/// The `unresolved_refs` values that mark a reference failed under the tail a later sync retries it by: `status`
/// `failed`, `name_tail` the `reference_name_tail` of `reference_name` and `reference_kind`, and `module_parked` 1
/// when that tail starts with `module:`, else 0.
pub fn parked_values(reference_name: &str, reference_kind: ReferenceKind) -> BTreeMap<String, TypedValue> {
    let tail = reference_name_tail(reference_name, Some(reference_kind.as_str()));
    let parked = i64::from(tail.starts_with("module:"));
    BTreeMap::from([
        ("status".to_string(), TypedValue::Text("failed".into())),
        ("name_tail".to_string(), TypedValue::Text(tail)),
        ("module_parked".to_string(), TypedValue::Int(parked)),
    ])
}

/// `unresolved_refs.id IN (ids)`, each id bound as an integer in the order given, repeats kept.
/// `delete_reference_rows`, `park_reference_rows`, `Store::requeue_parked_references_by_language` and
/// `Store::requeue_retryable_parked_references` use it for each chunk of row ids.
pub fn reference_ids_in(ids: &[i64]) -> StoragePredicate {
    let values = ids.iter().map(|id| TypedValue::Int(*id)).collect();
    StoragePredicate::In(Column::new("unresolved_refs", "id"), values)
}
