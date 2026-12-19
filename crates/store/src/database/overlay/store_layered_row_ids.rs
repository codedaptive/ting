//! `LayeredRowIds for Store`: a full index's edges and references by its own row ids.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::{Edge, UnresolvedReference};

use super::layered_row_ids::LayeredRowIds;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::reads::id_and_edge::id_and_edge;
use crate::row::unresolved_reference_from_row;
use crate::row::SqlValue;

/// A single layer at depth 0: its layered ids are its SQLite row ids, and every row it holds is shown. Each call reads
/// this store's own file, never routing through `Store::layer`. The stores that answer it are the bottom of a stack
/// and a `LayeredStore`'s own overlay file, neither of which is an overlay write handle (`LayeredStore::into_store`);
/// a handle stacked under a `LayeredStore` would answer from its overlay file alone. The edge lists
/// and the node row ids read one query per `IN_CHUNK` endpoints or ids (`text_in_chunks`), in no particular order.
impl LayeredRowIds for Store {
    fn edges_out_of_with_ids(&self, sources: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError> {
        edges_with_ids(self, "source", sources)
    }

    fn edges_into_with_ids(&self, targets: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError> {
        edges_with_ids(self, "target", targets)
    }

    fn edge_by_row_id(&self, id: i64) -> Result<Option<Edge>, StoreError> {
        let rows = self.rows();
        let found = query_mapped(rows.as_ref(), "edges", Some(&id_is("edges", id)), &[], Some(1), id_and_edge)?;
        Ok(found.into_iter().next().map(|(_, edge)| edge))
    }

    fn reference_by_row_id(&self, id: i64) -> Result<Option<UnresolvedReference>, StoreError> {
        let rows = self.rows();
        let predicate = id_is("unresolved_refs", id);
        let found = query_mapped(rows.as_ref(), "unresolved_refs", Some(&predicate), &[], Some(1), unresolved_reference_from_row)?;
        Ok(found.into_iter().next())
    }

    fn references_by_row_ids(&self, ids: &[i64]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.own_references_by_row_ids(ids)
    }

    fn node_row_ids(&self, ids: &[&str]) -> Result<Vec<(i64, String)>, StoreError> {
        let rows = self.rows();
        let mut found = Vec::new();
        for predicate in text_in_chunks("nodes", "id", ids) {
            for row in projected(rows.as_ref(), "nodes", &["row_id", "id"], &predicate)? {
                if let (Some(SqlValue::Integer(row_id)), Some(SqlValue::Text(id))) = (row.get("row_id"), row.get("id")) {
                    found.push((*row_id, id.clone()));
                }
            }
        }
        Ok(found)
    }

    fn node_targets_by_names(&self, names: &[&str]) -> Result<Vec<(i64, String, String)>, StoreError> {
        let rows = self.rows();
        let mut found = Vec::new();
        for predicate in text_in_chunks("nodes", "name", names) {
            for mut row in projected(rows.as_ref(), "nodes", &["row_id", "id", "name"], &predicate)? {
                if let (Some(SqlValue::Integer(row_id)), Some(SqlValue::Text(id)), Some(SqlValue::Text(name))) =
                    (row.remove("row_id"), row.remove("id"), row.remove("name"))
                {
                    found.push((row_id, id, name));
                }
            }
        }
        Ok(found)
    }
}

/// The edges whose `endpoint` column is any of `values`, every kind, each with its row id.
fn edges_with_ids(store: &Store, endpoint: &str, values: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError> {
    let rows = store.rows();
    let mut edges = Vec::new();
    for predicate in text_in_chunks("edges", endpoint, values) {
        edges.extend(query_mapped(rows.as_ref(), "edges", Some(&predicate), &[], None, id_and_edge)?);
    }
    Ok(edges)
}

/// `table.id = id`.
fn id_is(table: &str, id: i64) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Int(id))
}
