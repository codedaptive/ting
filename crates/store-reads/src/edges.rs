use persistence_kit::StoragePredicate;
use shared::Edge;
use shared::EdgeKind;
use shared::FileRecord;
use std::collections::BTreeMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::ascending;
use store_query::kinds_in;
use store_query::query_mapped;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::edge_from_row;
use store_row::file_record_from_row;
use store_row::sql_row;
use store_row::RowError;
use store_row::SqlValue;

/// `edges_of_kind`: the edges of some kinds across the whole graph.
pub fn edges_of_kind(db: &Database, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
    query_mapped(
        db.rows().as_ref(),
        "edges",
        kinds_in("edges", kinds).as_ref(),
        &ascending("edges", &["id"]),
        None,
        edge_from_row,
    )
}

/// `edges_out`: the edges out of one node.
pub fn edges_out(db: &Database, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
    let endpoint = text_eq("edges", "source", id);
    let predicate = match kinds_in("edges", kinds) {
        Some(kinds) => StoragePredicate::And(vec![endpoint, kinds]),
        None => endpoint,
    };
    let order = ascending("edges", &["kind", "target", "line", "col"]);
    query_mapped(db.rows().as_ref(), "edges", Some(&predicate), &order, None, edge_from_row)
}

/// `edges_out_of`: the edges out of many nodes at once.
pub fn edges_out_of(db: &Database, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
    let mut edges = Vec::new();
    for endpoints in text_in_chunks("edges", "source", ids) {
        let predicate = match kinds_in("edges", kinds) {
            Some(kinds) => StoragePredicate::And(vec![endpoints, kinds]),
            None => endpoints,
        };
        let rows = db.rows();
        let rows = rows.as_ref();
        edges.extend(query_mapped(
            rows,
            "edges",
            Some(&predicate),
            &ascending("edges", &["source", "kind", "id"]),
            None,
            edge_from_row,
        )?);
    }
    Ok(edges)
}

/// `file_by_path`: one file record.
pub fn file_by_path(db: &Database, path: &str) -> Result<Option<FileRecord>, StoreError> {
    let predicate = text_eq("files", "path", path);
    let rows = db.rows();
    let rows = rows.as_ref();
    let found = query_mapped(rows, "files", Some(&predicate), &[], Some(1), file_record_from_row)?;
    Ok(found.into_iter().next())
}

/// `file_hashes`: every file's path and content hash.
pub fn file_hashes(db: &Database) -> Result<Vec<(String, String)>, StoreError> {
    let order = ascending("files", &["path"]);
    let rows = db
        .rows()
        .query_projected("files", &["path", "content_hash"], None, &order, None, None)
        .map_err(StoreError::Kit)?;
    rows.into_iter()
        .map(|row| {
            let row = sql_row(row).map_err(StoreError::Row)?;
            Ok((text(&row, "path")?, text(&row, "content_hash")?))
        })
        .collect()
}

/// The text in `column`; anything else is `RowError::WrongType` (`MissingColumn` when the query left it out).
fn text(row: &BTreeMap<String, SqlValue>, column: &'static str) -> Result<String, StoreError> {
    match row.get(column) {
        Some(SqlValue::Text(value)) => Ok(value.clone()),
        Some(other) => Err(StoreError::Row(RowError::WrongType { column, expected: "text", found: other.clone() })),
        None => Err(StoreError::Row(RowError::MissingColumn { column })),
    }
}
