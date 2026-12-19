use std::collections::{BTreeMap, BTreeSet, HashSet};

use persistence_kit::{RowStore, StoragePredicate, TypedValue};

use ::shared::Language;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::database::writes::reference_ids_in::reference_ids_in;
use crate::row::RowError;
use crate::row::SqlValue;

pub(in crate::database) fn requeue_parked_rows_by_language(
    rows: &dyn RowStore,
    language: Language,
    segments: Option<&[&str]>,
) -> Result<(usize, BTreeSet<String>), StoreError> {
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
        ids.push(id);
        files.insert(text_column(&row, "file_path")?.to_owned());
    }
    let values =
        BTreeMap::from([("status".to_owned(), TypedValue::Text("pending".into()))]);
    let mut changed = 0;
    for chunk in ids.chunks(IN_CHUNK) {
        changed += rows
            .update("unresolved_refs", values.clone(), &reference_ids_in(chunk))
            .map_err(StoreError::Kit)?;
    }
    Ok((changed, files))
}
