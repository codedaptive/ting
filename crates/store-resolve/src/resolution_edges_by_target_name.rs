//! `Store::resolution_edges_by_target_name`: the resolution edges into nodes of given names, for a sync's rebind.

use crate::edge_source_nodes;
use crate::ranked_resolution_edges;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Provenance;
use std::collections::HashMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::projected;
use store_query::query_mapped;
use store_query::text_in_chunks;
use store_reads::id_and_edge;
use store_row::SqlValue;
use store_types::ResolutionEdge;

/// `resolution_edges_by_target_name`: the resolution edges into nodes of given names, for a sync's rebind.
pub fn resolution_edges_by_target_name(
    db: &Database,
    names: &[&str],
    per_name_ceiling: usize,
    counted_up_to_edge_id: Option<i64>,
) -> Result<Vec<ResolutionEdge>, StoreError> {
    let rows = db.rows();
    let rows = rows.as_ref();
    // Target id -> (name, node row id).
    let mut targets: HashMap<String, (String, i64)> = HashMap::new();
    for predicate in text_in_chunks("nodes", "name", names) {
        for row in projected(rows, "nodes", &["row_id", "id", "name"], &predicate)? {
            if let (Some(SqlValue::Text(id)), Some(SqlValue::Text(name)), Some(SqlValue::Integer(row_id))) =
                (row.get("id"), row.get("name"), row.get("row_id"))
            {
                targets.insert(id.clone(), (name.clone(), *row_id));
            }
        }
    }
    let ids: Vec<&str> = targets.keys().map(String::as_str).collect();
    let mut edges = Vec::new();
    for into in text_in_chunks("edges", "target", &ids) {
        let predicate = StoragePredicate::And(vec![into, not_heuristic()]);
        edges.extend(query_mapped(rows, "edges", Some(&predicate), &[], None, id_and_edge)?);
    }
    ranked_resolution_edges(names, per_name_ceiling, counted_up_to_edge_id, &targets, edges, |kept| {
        edge_source_nodes(rows, kept)
    })
}

/// `provenance IS NULL OR provenance != 'heuristic'`, as the fork writes it (a plain `!=` drops NULLs).
fn not_heuristic() -> StoragePredicate {
    let provenance = || Column::new("edges", "provenance");
    StoragePredicate::Or(vec![
        StoragePredicate::IsNull(provenance()),
        StoragePredicate::Neq(provenance(), TypedValue::Text(Provenance::Heuristic.as_str().into())),
    ])
}
