//! `Store::resolution_edges_through`: resolution edges written through names, with each target's file.

use crate::edge_source_nodes;
use crate::through_names;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Provenance;
use std::collections::HashMap;
use std::collections::HashSet;
use store_connection::Database;
use store_kit::StoreError;
use store_query::projected;
use store_query::text_column;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_reads::id_and_edge;
use store_reads::json_ref_name;
use store_row::sql_row;
use store_row::SqlValue;
use store_types::ResolutionEdge;

/// `resolution_edges_through`: resolution edges written through names, with each target's file.
pub fn resolution_edges_through(
    db: &Database,
    file_path: &str,
    names: &[&str],
) -> Result<Vec<(ResolutionEdge, String)>, StoreError> {
    let wanted: HashSet<_> = names.iter().copied().collect();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let rows = db.rows();
    let rows = rows.as_ref();
    let predicate = text_eq("nodes", "file_path", file_path);
    let sources = projected(rows, "nodes", &["id"], &predicate)?;
    let ids = sources.iter().map(|row| text_column(row, "id")).collect::<Result<Vec<_>, _>>()?;
    let mut edges = Vec::new();
    for source in text_in_chunks("edges", "source", &ids) {
        let provenance = Column::new("edges", "provenance");
        let predicate = StoragePredicate::And(vec![
            source,
            StoragePredicate::Neq(Column::new("edges", "kind"), TypedValue::Text("contains".into())),
            StoragePredicate::Or(vec![
                StoragePredicate::IsNull(provenance.clone()),
                StoragePredicate::Neq(provenance, TypedValue::Text(Provenance::Heuristic.as_str().into())),
            ]),
        ]);
        for row in rows.query("edges", Some(&predicate), &[], None, None).map_err(StoreError::Kit)? {
            let row = sql_row(row).map_err(StoreError::Row)?;
            let Some(SqlValue::Text(metadata)) = row.get("metadata") else {
                continue;
            };
            let Some(name) = json_ref_name(metadata) else {
                continue;
            };
            if !through_names(&name, &wanted) {
                continue;
            }
            edges.push(id_and_edge(&row).map_err(StoreError::Row)?);
        }
    }
    let sources = edge_source_nodes(rows, &edges)?;
    let ids: Vec<_> = edges.iter().map(|(_, edge)| edge.target.as_str()).collect();
    let mut targets = HashMap::new();
    for predicate in text_in_chunks("nodes", "id", &ids) {
        for row in projected(rows, "nodes", &["id", "file_path"], &predicate)? {
            targets.insert(text_column(&row, "id")?.to_owned(), text_column(&row, "file_path")?.to_owned());
        }
    }
    Ok(edges
        .into_iter()
        .filter_map(|(edge_id, edge)| {
            let (source_file_path, source_language) = sources.get(&edge.source)?.clone();
            let target_file_path = targets.get(&edge.target)?.clone();
            Some((ResolutionEdge { edge_id, edge, source_file_path, source_language }, target_file_path))
        })
        .collect())
}
