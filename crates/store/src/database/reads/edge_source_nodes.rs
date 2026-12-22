//! `edge_source_nodes`: where the source nodes of some edges are.

use std::collections::HashMap;

use persistence_kit::RowStore;

use ::shared::Edge;
use ::shared::Language;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::RowError;
use crate::row::SqlValue;

/// Source node id -> (file path, language), for the stored source nodes of `edges`, read with only those three
/// columns, one query per `IN_CHUNK` ids. A source not stored has no entry. Unknown language text is
/// `RowError::UnknownValue`, as in `node_from_row`.
pub(in crate::database) fn edge_source_nodes(
    rows: &dyn RowStore,
    edges: &[(i64, Edge)],
) -> Result<HashMap<String, (String, Language)>, StoreError> {
    let ids: Vec<&str> = edges.iter().map(|(_, edge)| edge.source.as_str()).collect();
    let mut sources = HashMap::new();
    for predicate in text_in_chunks("nodes", "id", &ids) {
        for row in projected(rows, "nodes", &["id", "file_path", "language"], &predicate)? {
            let (
                Some(SqlValue::Text(id)),
                Some(SqlValue::Text(file)),
                Some(SqlValue::Text(language)),
            ) = (row.get("id"), row.get("file_path"), row.get("language"))
            else {
                continue;
            };
            let language = language.parse().map_err(|_| {
                StoreError::Row(RowError::UnknownValue {
                    column: "language",
                    value: language.clone(),
                })
            })?;
            sources.insert(id.clone(), (file.clone(), language));
        }
    }
    Ok(sources)
}
