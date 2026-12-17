//! `Store::resolution_edges_by_source_language`: resolution edges leaving a language's stored nodes.

use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Provenance;
use std::collections::HashMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::projected;
use store_query::text_column;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::edge_from_row;
use store_row::sql_row;
use store_row::RowError;
use store_row::SqlValue;
use store_types::ResolutionEdge;

/// `resolution_edges_by_source_language`: resolution edges leaving a language's stored nodes.
pub fn resolution_edges_by_source_language(
    db: &Database,
    language: Language,
) -> Result<Vec<ResolutionEdge>, StoreError> {
    let rows = db.rows();
    let rows = rows.as_ref();
    let predicate = text_eq("nodes", "language", language.as_str());
    let mut sources = HashMap::new();
    // The Kit has no join. Project just the source context, then read edges by source in bounded chunks.
    for row in projected(rows, "nodes", &["id", "file_path"], &predicate)? {
        sources.insert(text_column(&row, "id")?.to_owned(), text_column(&row, "file_path")?.to_owned());
    }
    let ids: Vec<&str> = sources.keys().map(String::as_str).collect();
    let mut found = Vec::new();
    for source in text_in_chunks("edges", "source", &ids) {
        let provenance = Column::new("edges", "provenance");
        let predicate = StoragePredicate::And(vec![
            source,
            StoragePredicate::Neq(Column::new("edges", "kind"), TypedValue::Text(EdgeKind::Contains.as_str().into())),
            // SQL != alone excludes NULL, but the fork explicitly keeps it.
            StoragePredicate::Or(vec![
                StoragePredicate::IsNull(provenance.clone()),
                StoragePredicate::Neq(provenance, TypedValue::Text(Provenance::Heuristic.as_str().into())),
            ]),
        ]);
        for row in rows.query("edges", Some(&predicate), &[], None, None).map_err(StoreError::Kit)? {
            let row = sql_row(row).map_err(StoreError::Row)?;
            let edge = edge_from_row(&row).map_err(StoreError::Row)?;
            let edge_id = match row.get("id") {
                Some(SqlValue::Integer(id)) => *id,
                found => {
                    return Err(StoreError::Row(RowError::WrongType {
                        column: "id",
                        expected: "integer",
                        found: found.cloned().unwrap_or(SqlValue::Null),
                    }))
                }
            };
            found.push(ResolutionEdge {
                edge_id,
                source_file_path: sources[&edge.source].clone(),
                source_language: language,
                edge,
            });
        }
    }
    Ok(found)
}
