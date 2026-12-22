use std::collections::HashMap;

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use ::shared::{EdgeKind, Language, Provenance};
use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::reads::resolution_edge::ResolutionEdge;
use crate::row::edge_from_row;
use crate::row::sql_row;
use crate::row::RowError;
use crate::row::SqlValue;

pub(in crate::database) fn resolution_edges_from_sources(
    rows: &dyn RowStore,
    sources: &HashMap<String, (String, Language)>,
) -> Result<Vec<ResolutionEdge>, StoreError> {
    let ids: Vec<&str> = sources.keys().map(String::as_str).collect();
    let mut found = Vec::new();
    for source in text_in_chunks("edges", "source", &ids) {
        let provenance = Column::new("edges", "provenance");
        let predicate = StoragePredicate::And(vec![
            source,
            StoragePredicate::Neq(
                Column::new("edges", "kind"),
                TypedValue::Text(EdgeKind::Contains.as_str().into()),
            ),
            StoragePredicate::Or(vec![
                StoragePredicate::IsNull(provenance.clone()),
                StoragePredicate::Neq(
                    provenance,
                    TypedValue::Text(Provenance::Heuristic.as_str().into()),
                ),
            ]),
        ]);
        for row in rows
            .query("edges", Some(&predicate), &[], None, None)
            .map_err(StoreError::Kit)?
        {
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
            let (path, language) = &sources[&edge.source];
            found.push(ResolutionEdge {
                edge_id,
                source_file_path: path.clone(),
                source_language: *language,
                edge,
            });
        }
    }
    Ok(found)
}
