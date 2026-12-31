use std::collections::BTreeMap;

use persistence_kit::{Column, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};

use super::hidden_region::HiddenRegion;
use super::read_path_state::read_path_state;
use crate::database::base::backend_error::backend_error;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::database::query::text_eq::text_eq;
use crate::row::{edge_from_row, sql_row, unresolved_reference_from_row};

impl HiddenRegion {
    pub(super) fn snapshot(&mut self, rows: &dyn RowStore, table: &str, values: &BTreeMap<String, TypedValue>) -> StorageResult<()> {
        match table {
            "files" | "path_tombstones" => path(self, rows, text(values, "path")?),
            "layer_node_pairs" => {
                let base = text(values, "base_node_id")?;
                snapshot_pairs(self, rows, base)?;
                let predicate = text_eq(table, "layer_node_id", text(values, "layer_node_id")?);
                for old in rows.query_projected(table, &["base_node_id"], Some(&predicate), &[], None, None)? {
                    snapshot_pairs(self, rows, text(&old.values, "base_node_id")?)?;
                }
                Ok(())
            }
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

fn snapshot_pairs(region: &mut HiddenRegion, rows: &dyn RowStore, base: &str) -> StorageResult<()> {
    if !region.pairs.contains_key(base) {
        let predicate = text_eq("layer_node_pairs", "base_node_id", base);
        let held = rows.query_projected("layer_node_pairs", &["layer_node_id"], Some(&predicate), &[], None, None)?;
        let layers = held.iter().map(|row| text(&row.values, "layer_node_id").map(String::from));
        region.pairs.insert(base.into(), layers.collect::<StorageResult<_>>()?);
    }
    Ok(())
}

fn path(region: &mut HiddenRegion, rows: &dyn RowStore, path: &str) -> StorageResult<()> {
    if !region.paths.contains_key(path) {
        region.paths.insert(path.into(), read_path_state(rows, path).map_err(backend_error)?);
    }
    Ok(())
}

fn key(region: &mut HiddenRegion, rows: &dyn RowStore, table: &str, values: &BTreeMap<String, TypedValue>) -> StorageResult<()> {
    let pairs = HiddenRegion::columns(table).iter().map(|&name| (name, values[name].clone()));
    let row = sql_row(StorageRow::from_pairs(pairs.clone())).map_err(backend_error)?;
    let exists = |table| {
        let terms = pairs.clone().map(|(name, value)| StoragePredicate::Eq(Column::new(table, name), value));
        rows.count(table, Some(&StoragePredicate::And(terms.collect()))).map(|n| n != 0)
    };
    if table == "reference_overrides" {
        let key = ReferenceKey::from(&unresolved_reference_from_row(&row).map_err(backend_error)?);
        if let std::collections::hash_map::Entry::Vacant(entry) = region.reference_keys.entry(key) {
            entry.insert(exists(table)?);
        }
    } else {
        let key = EdgeKey::from(&edge_from_row(&row).map_err(backend_error)?);
        if let std::collections::hash_map::Entry::Vacant(entry) = region.edge_keys.entry(key) {
            entry.insert((exists("edge_overrides")?, exists("edges")?));
        }
    }
    Ok(())
}

fn text<'a>(values: &'a BTreeMap<String, TypedValue>, name: &str) -> StorageResult<&'a str> {
    match values.get(name) {
        Some(TypedValue::Text(value)) => Ok(value),
        _ => Err(backend_error(format!("missing text column {name}"))),
    }
}
