use crate::Store;
use graph_api::FailedReferencesBase;
use graph_api::LayerDepth;
use graph_api::LayeredRowIds;
use graph_api::OverlayBase;
use graph_data::GraphError;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Edge;
use shared_model::UnresolvedReference;
use store_kit::StoreError;
use store_query::projected;
use store_query::query_mapped;
use store_query::text_in_chunks;
use store_reads::id_and_edge;
use store_row::unresolved_reference_from_row;
use store_row::SqlValue;

/// A single layer at depth 0: its layered ids are its SQLite row ids, and every row it holds is shown. Each call reads
/// this store's own file, never routing through `Store::layer`. The stores that answer it are the bottom of a stack
/// and a `LayeredStore`'s own overlay file, neither of which is an overlay write handle (`LayeredStore::into_store`);
/// a handle stacked under a `LayeredStore` would answer from its overlay file alone. The edge lists
/// and the node row ids read one query per `IN_CHUNK` endpoints or ids (`text_in_chunks`), in no particular order.
impl LayeredRowIds for Store {
    fn edges_out_of_with_ids(&self, sources: &[&str]) -> Result<Vec<(i64, Edge)>, GraphError> {
        Ok(edges_with_ids(self, "source", sources)?)
    }

    fn edges_into_with_ids(&self, targets: &[&str]) -> Result<Vec<(i64, Edge)>, GraphError> {
        Ok(edges_with_ids(self, "target", targets)?)
    }

    fn edge_by_row_id(&self, id: i64) -> Result<Option<Edge>, GraphError> {
        let rows = self.db().rows();
        let found = query_mapped(rows.as_ref(), "edges", Some(&id_is("edges", id)), &[], Some(1), id_and_edge)?;
        Ok(found.into_iter().next().map(|(_, edge)| edge))
    }

    fn reference_by_row_id(&self, id: i64) -> Result<Option<UnresolvedReference>, GraphError> {
        let rows = self.db().rows();
        let predicate = id_is("unresolved_refs", id);
        let found = query_mapped(
            rows.as_ref(),
            "unresolved_refs",
            Some(&predicate),
            &[],
            Some(1),
            unresolved_reference_from_row,
        )?;
        Ok(found.into_iter().next())
    }

    fn node_row_ids(&self, ids: &[&str]) -> Result<Vec<(i64, String)>, GraphError> {
        let rows = self.db().rows();
        let mut found = Vec::new();
        for predicate in text_in_chunks("nodes", "id", ids) {
            for row in projected(rows.as_ref(), "nodes", &["row_id", "id"], &predicate)? {
                if let (Some(SqlValue::Integer(row_id)), Some(SqlValue::Text(id))) = (row.get("row_id"), row.get("id"))
                {
                    found.push((*row_id, id.clone()));
                }
            }
        }
        Ok(found)
    }
}

/// The edges whose `endpoint` column is any of `values`, every kind, each with its row id.
fn edges_with_ids(store: &Store, endpoint: &str, values: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError> {
    let rows = store.db().rows();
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

/// A full index sits at depth 0: its row ids are its own SQLite row ids, unchanged.
impl LayerDepth for Store {
    fn layer_depth(&self) -> u32 {
        0
    }
}

/// A full index answers its own failed references by tail or full name, unpaired (the inherent reads); an overlay
/// write handle (`LayeredStore::into_store`) answers its stack's merged ones, as its other reads do.
impl FailedReferencesBase for Store {
    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, GraphError> {
        if let Some(layer) = self.layer() {
            return layer.failed_references_by_tail_unpaired(tails);
        }
        Ok(store_resolve::failed_references_by_tail(self.db(), tails)?)
    }

    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, GraphError> {
        if let Some(layer) = self.layer() {
            return layer.failed_references_by_full_name_unpaired(names);
        }
        Ok(store_resolve::failed_references_by_full_name(self.db(), names)?)
    }
}

impl OverlayBase for Store {}
