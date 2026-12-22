//! `Store::resolution_edges_by_source_language`: resolution edges leaving a language's stored nodes.

use std::collections::HashMap;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Provenance;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::reads::resolution_edge::ResolutionEdge;
use crate::row::edge_from_row;
use crate::row::sql_row;
use crate::row::RowError;
use crate::row::SqlValue;

impl Store {
    /// Edges from stored source nodes of `language`, except `contains` and heuristic edges (the fork's
    /// `getResolutionEdgesBySourceLanguage`). Null provenance is kept. The target need not exist. Each result
    /// carries its stored id and source file/language; result order is unspecified, as in the fork's query.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view with layered edge
    /// ids, the ids the handle's row-id writes (`replace_edges_with_references`, `delete_edges_by_id`) take
    /// (`LayeredStore::layered_resolution_edges_by_source_language`).
    pub fn resolution_edges_by_source_language(
        &self,
        language: Language,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_resolution_edges_by_source_language(language);
        }
        let rows = self.rows();
        let rows = rows.as_ref();
        let predicate = text_eq("nodes", "language", language.as_str());
        let mut sources = HashMap::new();
        // The Kit has no join. Project just the source context, then read edges by source in bounded chunks.
        for row in projected(rows, "nodes", &["id", "file_path"], &predicate)? {
            sources.insert(
                text_column(&row, "id")?.to_owned(),
                text_column(&row, "file_path")?.to_owned(),
            );
        }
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
                // SQL != alone excludes NULL, but the fork explicitly keeps it.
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
}
