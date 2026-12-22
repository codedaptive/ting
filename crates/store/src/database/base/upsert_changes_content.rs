use std::collections::BTreeMap;

use persistence_kit::{Column, RowStore, StorageError, StoragePredicate, StorageResult, TypedValue};

use crate::database::base::is_content_table::is_content_table;
use crate::database::base::is_file_stat_column::is_file_stat_column;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;
use crate::database::query::text_eq::text_eq;
use crate::row::{file_record_to_columns, storage_values};

pub(in crate::database) fn upsert_changes_content(
    rows: &dyn RowStore,
    base: Option<&(dyn FileReads + Sync)>,
    table: &str,
    values: &BTreeMap<String, TypedValue>,
) -> StorageResult<bool> {
    if table != "files" {
        return Ok(is_content_table(table));
    }
    let Some(path) = values.get("path") else {
        return Ok(true);
    };
    let columns: Vec<&str> = values.keys().map(String::as_str).collect();
    let by_path = StoragePredicate::Eq(Column::new("files", "path"), path.clone());
    let stored = rows.query_projected("files", &columns, Some(&by_path), &[], Some(1), None)?;
    let stored = match stored.into_iter().next() {
        Some(row) => row.values,
        None => match (base, path) {
            (Some(base), TypedValue::Text(path)) => match base_row(rows, base, path)? {
                Some(row) => row,
                None => return Ok(true),
            },
            _ => return Ok(true),
        },
    };
    Ok(values
        .iter()
        .filter(|(column, _)| !is_file_stat_column(column))
        .any(|(column, value)| stored.get(column) != Some(value)))
}

fn base_row(
    rows: &dyn RowStore,
    base: &(dyn FileReads + Sync),
    path: &str,
) -> StorageResult<Option<BTreeMap<String, TypedValue>>> {
    if rows.count("path_tombstones", Some(&text_eq("path_tombstones", "path", path)))? > 0 {
        return Ok(None);
    }
    let Some(record) = base.file_by_path(path).map_err(storage_error)? else {
        return Ok(None);
    };
    let columns = file_record_to_columns(&record).map_err(|error| storage_error(StoreError::Row(error)))?;
    Ok(Some(storage_values(columns)))
}

fn storage_error(error: StoreError) -> StorageError {
    match error {
        StoreError::Kit(error) => error,
        other => StorageError::BackendError { underlying: other.to_string() },
    }
}
