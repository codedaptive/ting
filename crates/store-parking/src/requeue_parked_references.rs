use crate::reference_ids_in;
use crate::retryable_parked_ids;
use persistence_kit::Column;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Language;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use store_connection::Database;
use store_kit::StoreError;
use store_query::projected;
use store_query::text_column;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_query::IN_CHUNK;
use store_row::RowError;
use store_row::SqlValue;

/// `requeue_parked_references`: put parked (failed) references back to pending, all or by tail.
pub fn requeue_parked_references(db: &Database, names: Option<&[&str]>) -> Result<usize, StoreError> {
    db.write_transaction(|rows| {
        let Some(names) = names else {
            return requeue(rows, failed());
        };
        let mut changed = 0;
        for tails in text_in_chunks("unresolved_refs", "name_tail", names) {
            changed += requeue(rows, StoragePredicate::And(vec![failed(), tails]))?;
        }
        Ok(changed)
    })
}

/// `unresolved_refs.status = 'failed'`.
fn failed() -> StoragePredicate {
    StoragePredicate::Eq(Column::new("unresolved_refs", "status"), TypedValue::Text("failed".into()))
}

/// Set `status` to `pending` on the rows matching `predicate`; the rows changed.
fn requeue(rows: &dyn RowStore, predicate: StoragePredicate) -> Result<usize, StoreError> {
    let values = BTreeMap::from([("status".to_string(), TypedValue::Text("pending".into()))]);
    rows.update("unresolved_refs", values, &predicate).map_err(StoreError::Kit)
}

/// `requeue_parked_references_by_language`: reopen a language's failed references, all or by dotted part.
pub fn requeue_parked_references_by_language(
    db: &Database,
    language: Language,
    segments: Option<&[&str]>,
) -> Result<(usize, BTreeSet<String>), StoreError> {
    db.write_transaction(|rows| {
        let wanted = segments.map(|parts| parts.iter().copied().collect::<HashSet<_>>());
        let mut files = BTreeSet::new();
        if wanted.as_ref().is_some_and(HashSet::is_empty) {
            return Ok((0, files));
        }
        let predicate = StoragePredicate::And(vec![
            text_eq("unresolved_refs", "status", "failed"),
            text_eq("unresolved_refs", "language", language.as_str()),
        ]);
        let mut ids = Vec::new();
        for row in projected(rows, "unresolved_refs", &["id", "reference_name", "file_path"], &predicate)? {
            let name = text_column(&row, "reference_name")?;
            if wanted.as_ref().is_some_and(|parts| !name.split('.').any(|part| parts.contains(part))) {
                continue;
            }
            let id = match row.get("id") {
                Some(SqlValue::Integer(id)) => *id,
                found => {
                    return Err(StoreError::Row(RowError::WrongType {
                        column: "id",
                        expected: "integer",
                        found: found.cloned().unwrap_or(SqlValue::Null),
                    }))
                }
            };
            ids.push(id);
            files.insert(text_column(&row, "file_path")?.to_owned());
        }
        let values = BTreeMap::from([("status".to_owned(), TypedValue::Text("pending".into()))]);
        let mut changed = 0;
        // Keep each update below SQLite's parameter limit; all chunks are in this same transaction.
        for chunk in ids.chunks(IN_CHUNK) {
            changed +=
                rows.update("unresolved_refs", values.clone(), &reference_ids_in(chunk)).map_err(StoreError::Kit)?;
        }
        Ok((changed, files))
    })
}

/// `requeue_retryable_parked_references`: reopen the failed references the fork would retry by name.
pub fn requeue_retryable_parked_references(
    db: &Database,
    names: &[&str],
    per_name_ceiling: usize,
    per_module_ceiling: usize,
) -> Result<usize, StoreError> {
    db.write_transaction(|rows| {
        let ids: Vec<i64> =
            retryable_parked_ids(rows, names, per_name_ceiling, per_module_ceiling)?.into_iter().collect();
        let values = BTreeMap::from([("status".into(), TypedValue::Text("pending".into()))]);
        let mut changed = 0;
        for chunk in ids.chunks(IN_CHUNK) {
            changed +=
                rows.update("unresolved_refs", values.clone(), &reference_ids_in(chunk)).map_err(StoreError::Kit)?;
        }
        Ok(changed)
    })
}
