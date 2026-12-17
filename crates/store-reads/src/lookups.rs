use persistence_kit::TypedValue;
use shared_model::Node;
use shared_model::NodeKind;
use store_connection::Database;
use store_kit::StoreError;
use store_query::ascending;
use store_query::query_mapped;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::node_from_row;

/// `metadata`: read one project metadata value.
pub fn metadata(db: &Database, key: &str) -> Result<Option<String>, StoreError> {
    let predicate = text_eq("project_metadata", "key", key);
    let found = db
        .rows()
        .query_projected("project_metadata", &["value"], Some(&predicate), &[], Some(1), None)
        .map_err(StoreError::Kit)?;
    Ok(found.into_iter().find_map(|row| match row.get("value") {
        Some(TypedValue::Text(value)) => Some(value.clone()),
        _ => None,
    }))
}

/// `node_by_id`: one node by its id.
pub fn node_by_id(db: &Database, id: &str) -> Result<Option<Node>, StoreError> {
    let predicate = text_eq("nodes", "id", id);
    let found = query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &[], Some(1), node_from_row)?;
    Ok(found.into_iter().next())
}

/// `nodes_by_file`: the nodes of one file.
pub fn nodes_by_file(db: &Database, file_path: &str) -> Result<Vec<Node>, StoreError> {
    let predicate = text_eq("nodes", "file_path", file_path);
    let order = ascending("nodes", &["start_line", "id"]);
    query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &order, None, node_from_row)
}

/// `nodes_by_ids`: the nodes with any of many ids.
pub fn nodes_by_ids(db: &Database, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
    let mut nodes = Vec::new();
    for predicate in text_in_chunks("nodes", "id", ids) {
        nodes.extend(query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &[], None, node_from_row)?);
    }
    Ok(nodes)
}

/// `nodes_by_kind`: every node of one kind.
pub fn nodes_by_kind(db: &Database, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
    let predicate = text_eq("nodes", "kind", kind.as_str());
    let order = ascending("nodes", &["file_path", "start_line", "id"]);
    query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &order, None, node_from_row)
}

/// `nodes_by_lower_name`: nodes by name, ignoring ASCII case.
pub fn nodes_by_lower_name(db: &Database, name: &str) -> Result<Vec<Node>, StoreError> {
    let predicate = text_eq("nodes", "name_lower", &name.to_ascii_lowercase());
    let order = ascending("nodes", &["file_path", "start_line", "id"]);
    query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &order, None, node_from_row)
}

/// `nodes_by_name`: nodes with one exact name.
pub fn nodes_by_name(db: &Database, name: &str) -> Result<Vec<Node>, StoreError> {
    let predicate = text_eq("nodes", "name", name);
    let order = ascending("nodes", &["file_path", "start_line", "id"]);
    query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &order, None, node_from_row)
}
