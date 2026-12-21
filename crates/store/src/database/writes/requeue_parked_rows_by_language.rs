use std::sync::atomic::AtomicBool;
use std::collections::{BTreeSet, HashSet};

use persistence_kit::{RowStore, StoragePredicate};

use ::shared::Language;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_eq::text_eq;
use crate::database::writes::requeue_matched_rows::requeue_matched_rows;
use crate::database::writes::StopOutcome;
use crate::row::RowError;
use crate::row::SqlValue;

pub(in crate::database) fn requeue_parked_rows_by_language(
    rows: &dyn RowStore,
    language: Language,
    segments: Option<&[&str]>,
    stop: Option<&AtomicBool>,
) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError> {
    let wanted = segments.map(|parts| parts.iter().copied().collect::<HashSet<_>>());
    if wanted.as_ref().is_some_and(HashSet::is_empty) {
        return Ok(StopOutcome { value: (0, BTreeSet::new()), stopped: false });
    }
    let predicate = StoragePredicate::And(vec![
        text_eq("unresolved_refs", "status", "failed"),
        text_eq("unresolved_refs", "language", language.as_str()),
    ]);
    let mut matches = Vec::new();
    for row in projected(
        rows,
        "unresolved_refs",
        &["id", "reference_name", "file_path"],
        &predicate,
    )? {
        let name = text_column(&row, "reference_name")?;
        if wanted
            .as_ref()
            .is_some_and(|parts| !name.split('.').any(|part| parts.contains(part)))
        {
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
        matches.push((id, text_column(&row, "file_path")?.to_owned()));
    }
    requeue_matched_rows(rows, matches, stop)
}
