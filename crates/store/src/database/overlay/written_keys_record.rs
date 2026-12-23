use std::collections::BTreeMap;

use persistence_kit::{RowStore, StorageError, StoragePredicate, StorageResult, StorageRow, TypedValue};

use super::hidden_region::HiddenRegion;
use super::written_keys::WrittenKeys;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::row::{edge_from_row, sql_row, unresolved_reference_from_row};

type Values = BTreeMap<String, TypedValue>;

impl WrittenKeys {
    pub(super) fn record(
        &mut self,
        rows: &dyn RowStore,
        table: &str,
        values: Option<&Values>,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<()> {
        if self.gave_up || !matches!(table, "edge_overrides" | "reference_overrides" | "unresolved_refs") {
            return Ok(());
        }
        if matches!(predicate, Some(StoragePredicate::IsTrue)) {
            self.gave_up = true;
            return Ok(());
        }
        if table == "unresolved_refs" {
            return self.copies(rows, values, predicate);
        }
        if predicate.is_some() {
            let columns = HiddenRegion::columns(table);
            for mut row in rows.query_projected(table, columns, predicate, &[], None, None)? {
                self.override_key(table, &row.values)?;
                if let Some(changes) = values {
                    row.values.extend(changes.clone());
                    self.override_key(table, &row.values)?;
                }
            }
        } else if let Some(values) = values {
            self.override_key(table, values)?;
        }
        Ok(())
    }

    fn override_key(&mut self, table: &str, values: &Values) -> StorageResult<()> {
        let row = sql_row(StorageRow::from_pairs(values.clone())).map_err(storage_error)?;
        if table == "edge_overrides" {
            self.edge_keys.insert(EdgeKey::from(&edge_from_row(&row).map_err(storage_error)?));
        } else {
            let reference = unresolved_reference_from_row(&row).map_err(storage_error)?;
            self.reference_keys.insert(ReferenceKey::from(&reference));
        }
        Ok(())
    }

    fn copies(
        &mut self,
        rows: &dyn RowStore,
        values: Option<&Values>,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<()> {
        if let Some(changes) = values {
            if let Some(TypedValue::Text(id)) = changes.get("from_node_id") {
                self.from_node_ids.insert(id.clone());
            }
            if predicate.is_none() {
                if let Some(TypedValue::Int(id)) = changes.get("id") {
                    self.removed_rows.insert(*id);
                }
                return Ok(());
            }
            if !changes.keys().any(|name| {
                matches!(name.as_str(), "id" | "copy_ordinal")
                    || HiddenRegion::columns("reference_overrides").contains(&name.as_str())
            }) {
                return Ok(());
            }
        }
        let columns = &["id", "from_node_id"];
        for row in rows.query_projected("unresolved_refs", columns, predicate, &[], None, None)? {
            if let Some(TypedValue::Int(id)) = row.values.get("id") {
                self.removed_rows.insert(*id);
            }
            if let Some(TypedValue::Text(id)) = row.values.get("from_node_id") {
                self.from_node_ids.insert(id.clone());
            }
        }
        Ok(())
    }
}

fn storage_error(error: impl std::fmt::Display) -> StorageError {
    StorageError::BackendError { underlying: error.to_string() }
}
