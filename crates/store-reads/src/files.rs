use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared::Edge;
use shared::EdgeKind;
use shared::FileRecord;
use shared::Language;
use shared::Node;
use shared::NodeKind;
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
use store_row::node_from_row;
use store_row::sql_row;
use store_row::RowError;
use store_row::SqlValue;

/// `all_files`: every file record.
pub fn all_files(db: &Database) -> Result<Vec<FileRecord>, StoreError> {
    let order = ascending("files", &["path"]);
    query_mapped(db.rows().as_ref(), "files", None, &order, None, file_record_from_row)
}

/// `cobol_files_by_stem`: the COBOL file nodes whose basename stem is one member name.
pub fn cobol_files_by_stem(db: &Database, member: &str) -> Result<Vec<Node>, StoreError> {
    let stem = member.to_ascii_lowercase();
    let name_lower = || Column::new("nodes", "name_lower");
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Gte(name_lower(), TypedValue::Text(format!("{stem}."))),
        StoragePredicate::Lt(name_lower(), TypedValue::Text(format!("{stem}/"))),
        text_eq("nodes", "kind", NodeKind::File.as_str()),
        text_eq("nodes", "language", Language::Cobol.as_str()),
    ]);
    let order = ascending("nodes", &["file_path"]);
    query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &order, None, node_from_row)
}

/// `distinct_node_names`: every node name, once.
pub fn distinct_node_names(db: &Database) -> Result<Vec<String>, StoreError> {
    let rows = db
        .rows()
        .query_projected("nodes", &["name"], None, &ascending("nodes", &["name"]), None, None)
        .map_err(StoreError::Kit)?;
    let mut names = rows
        .into_iter()
        .map(|row| text(&sql_row(row).map_err(StoreError::Row)?, "name"))
        .collect::<Result<Vec<String>, StoreError>>()?;
    names.dedup();
    Ok(names)
}

/// The text in `column`; anything else is `RowError::WrongType` (`MissingColumn` when the query left it out).
fn text(row: &BTreeMap<String, SqlValue>, column: &'static str) -> Result<String, StoreError> {
    match row.get(column) {
        Some(SqlValue::Text(value)) => Ok(value.clone()),
        Some(other) => Err(StoreError::Row(RowError::WrongType { column, expected: "text", found: other.clone() })),
        None => Err(StoreError::Row(RowError::MissingColumn { column })),
    }
}

/// `edges_in`: the edges into one node.
pub fn edges_in(db: &Database, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
    let endpoint = text_eq("edges", "target", id);
    let predicate = match kinds_in("edges", kinds) {
        Some(kinds) => StoragePredicate::And(vec![endpoint, kinds]),
        None => endpoint,
    };
    let order = ascending("edges", &["kind", "source", "line", "col"]);
    query_mapped(db.rows().as_ref(), "edges", Some(&predicate), &order, None, edge_from_row)
}

/// `edges_into`: the edges into many nodes at once.
pub fn edges_into(db: &Database, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
    let mut edges = Vec::new();
    for endpoints in text_in_chunks("edges", "target", ids) {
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
            &ascending("edges", &["target", "kind", "id"]),
            None,
            edge_from_row,
        )?);
    }
    Ok(edges)
}
