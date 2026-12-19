use std::collections::BTreeMap;

use persistence_kit::{Column, RowStore, StorageError, StoragePredicate, StorageResult, StorageRow, TypedValue};

use super::hidden_region::HiddenRegion;
use super::read_path_state::read_path_state;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::database::query::text_eq::text_eq;
use crate::row::{edge_from_row, sql_row, unresolved_reference_from_row};

impl HiddenRegion {
    pub(super) fn snapshot(&mut self, rows: &dyn RowStore, table: &str, values: &BTreeMap<String, TypedValue>) -> StorageResult<()> {
        match table {
            "files" | "path_tombstones" => path(self, rows, text(values, "path")?),
            "nodes" => {
                path(self, rows, text(values, "file_path")?)?;
                let id = text(values, "id")?;
                if !self.ids.contains_key(id) {
                    let predicate = text_eq("nodes", "id", id);
                    let held = rows.query_projected("nodes", &["file_path"], Some(&predicate), &[], None, None)?;
                    if let Some(old) = held.first() {
                        path(self, rows, text(&old.values, "file_path")?)?;
                    }
                    self.ids.insert(id.into(), !held.is_empty());
                }
                Ok(())
            }
            _ => key(self, rows, table, values),
        }
    }
}

fn path(region: &mut HiddenRegion, rows: &dyn RowStore, path: &str) -> StorageResult<()> {
    if !region.paths.contains_key(path) {
        region.paths.insert(path.into(), read_path_state(rows, path).map_err(storage_error)?);
    }
    Ok(())
}

fn key(region: &mut HiddenRegion, rows: &dyn RowStore, table: &str, values: &BTreeMap<String, TypedValue>) -> StorageResult<()> {
    let pairs = HiddenRegion::columns(table).iter().map(|&name| (name, values[name].clone()));
    let row = sql_row(StorageRow::from_pairs(pairs.clone())).map_err(storage_error)?;
    let exists = |table| {
        let terms = pairs.clone().map(|(name, value)| StoragePredicate::Eq(Column::new(table, name), value));
        rows.count(table, Some(&StoragePredicate::And(terms.collect()))).map(|n| n != 0)
    };
    if table == "reference_overrides" {
        let key = ReferenceKey::from(&unresolved_reference_from_row(&row).map_err(storage_error)?);
        if let std::collections::hash_map::Entry::Vacant(entry) = region.reference_keys.entry(key) {
            entry.insert(exists(table)?);
        }
    } else {
        let key = EdgeKey::from(&edge_from_row(&row).map_err(storage_error)?);
        if let std::collections::hash_map::Entry::Vacant(entry) = region.edge_keys.entry(key) {
            entry.insert((exists("edge_overrides")?, exists("edges")?));
        }
    }
    Ok(())
}

fn text<'a>(values: &'a BTreeMap<String, TypedValue>, name: &str) -> StorageResult<&'a str> {
    match values.get(name) {
        Some(TypedValue::Text(value)) => Ok(value),
        _ => Err(storage_error(format!("missing text column {name}"))),
    }
}

fn storage_error(error: impl std::fmt::Display) -> StorageError {
    StorageError::BackendError { underlying: error.to_string() }
}
