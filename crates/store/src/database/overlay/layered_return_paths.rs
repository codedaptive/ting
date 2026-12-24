use persistence_kit::{RowStore, TypedValue};

use super::delete_rows_with_ids::delete_rows_with_ids;
use super::layered_store::LayeredStore;
use super::override_rows::OverrideRows;
use super::reopened_base_references::reopened_base_references;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;
use crate::database::writes::reference_values::reference_values;
use crate::layer_file::OverrideCause;
use crate::row::edge_from_row;

impl LayeredStore {
    pub(in crate::database) fn return_paths_to_base(&self, paths: &[&str]) -> Result<(), StoreError> {
        let shadow = self.write_shadow()?;
        let (hidden, reopened) = reopened_base_references(&*self.base, &shadow, paths)?;
        self.layer_transaction(|rows| {
            for &path in paths {
                let base = self.base.nodes_by_file(path)?;
                let mut base_ids: Vec<&str> = base.iter().map(|node| node.id.as_str()).collect();
                base_ids.sort_unstable();
                let predicate = text_eq("nodes", "file_path", path);
                let local = rows
                    .query_projected("nodes", &["id"], Some(&predicate), &[], None, None)
                    .map_err(StoreError::Kit)?;
                let layer_only: Vec<&str> = local
                    .iter()
                    .filter_map(|row| match row.get("id") {
                        Some(TypedValue::Text(id)) => Some(id.as_str()),
                        _ => None,
                    })
                    .filter(|id| base_ids.binary_search(id).is_err())
                    .collect();
                let all = [base_ids.as_slice(), layer_only.as_slice()].concat();
                delete_rows_with_ids(rows, &[("edges", "source"), ("unresolved_refs", "from_node_id")], &all)?;
                delete_rows_with_ids(rows, &[("edges", "target")], &layer_only)?;
                delete_rows_with_ids(rows, &[("layer_node_pairs", "base_node_id")], &base_ids)?;
                remove_overrides(rows, &base_ids)?;
                for (table, column) in [
                    ("search_terms", "file_path"),
                    ("search_lengths", "file_path"),
                    ("synthesis_inputs", "file_path"),
                    ("nodes", "file_path"),
                    ("files", "path"),
                    ("path_tombstones", "path"),
                ] {
                    rows.delete(table, &text_eq(table, column, path)).map_err(StoreError::Kit)?;
                }
            }
            for reference in &reopened {
                rows.insert("unresolved_refs", reference_values(reference)?).map_err(StoreError::Kit)?;
            }
            for key in &hidden {
                OverrideRows::edge(key).hide_for(rows, &OverrideCause::UnpairedNode(key.target.clone()))?;
            }
            Ok(())
        })
    }
}

fn remove_overrides(rows: &dyn RowStore, base_ids: &[&str]) -> Result<(), StoreError> {
    for predicate in text_in_chunks("edge_overrides", "target", base_ids) {
        let incoming = query_mapped(rows, "edge_overrides", Some(&predicate), &[], None, edge_from_row)?;
        delete_edge_rows_by_key(rows, &incoming.iter().map(EdgeKey::from).collect::<Vec<_>>())?;
    }
    delete_rows_with_ids(
        rows,
        &[
            ("edge_override_causes", "source"),
            ("edge_override_causes", "target"),
            ("reference_override_causes", "from_node_id"),
            ("edge_overrides", "source"),
            ("edge_overrides", "target"),
            ("reference_overrides", "from_node_id"),
        ],
        base_ids,
    )
}
