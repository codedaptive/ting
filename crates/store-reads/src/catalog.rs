use graph_data::CatalogNode;
use persistence_kit::Column;
use persistence_kit::OrderClause;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Node;
use store_connection::Database;
use store_kit::StoreError;
use store_query::ascending;
use store_query::query_mapped;
use store_query::text_eq;
use store_row::catalog_node_from_row;
use store_row::node_from_row;
use store_row::sql_row;

/// The upper bound the fork appends to a prefix (`prefix + '￿'`): every name that starts with the prefix and
/// continues with a character below U+FFFF sorts under it. Kept as the fork has it, so both find the same names.
const PREFIX_END: char = '\u{FFFF}';

/// `nodes_by_name_prefix`: nodes whose name starts with a prefix.
pub fn nodes_by_name_prefix(db: &Database, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError> {
    let name = || Column::new("nodes", "name");
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Gte(name(), TypedValue::Text(prefix.to_string())),
        StoragePredicate::Lt(name(), TypedValue::Text(format!("{prefix}{PREFIX_END}"))),
    ]);
    let order = ascending("nodes", &["name"]);
    query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &order, Some(limit), node_from_row)
}

/// `nodes_by_qualified_name`: nodes with one exact qualified name.
pub fn nodes_by_qualified_name(db: &Database, qualified_name: &str) -> Result<Vec<Node>, StoreError> {
    let predicate = text_eq("nodes", "qualified_name", qualified_name);
    let order = ascending("nodes", &["file_path", "start_line", "id"]);
    query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &order, None, node_from_row)
}

/// The columns the catalog reads. `row_id` is the declared column equal to the row's SQLite rowid (`nodes_table`).
const CATALOG_COLUMNS: [&str; 7] = ["row_id", "id", "name", "qualified_name", "kind", "language", "file_path"];

/// The `nodes` rows matching `predicate`, ordered by `row_id` (SQLite's row order), at most `limit`, with only the
/// catalog columns read. A row that does not convert fails the whole call, as in `query_mapped`.
fn catalog_rows(
    rows: &dyn RowStore,
    predicate: &StoragePredicate,
    limit: Option<usize>,
) -> Result<Vec<CatalogNode>, StoreError> {
    let order = [OrderClause::ascending(Column::new("nodes", "row_id"))];
    rows.query_projected("nodes", &CATALOG_COLUMNS, Some(predicate), &order, limit, None)
        .map_err(StoreError::Kit)?
        .into_iter()
        .map(|row| {
            let row = sql_row(row).map_err(StoreError::Row)?;
            catalog_node_from_row(&row).map_err(StoreError::Row)
        })
        .collect()
}

/// `node_catalog_after`: the next page of the node catalog.
pub fn node_catalog_after(db: &Database, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, StoreError> {
    let predicate = StoragePredicate::Gt(Column::new("nodes", "row_id"), TypedValue::Int(after_row_id));
    catalog_rows(db.rows().as_ref(), &predicate, Some(limit))
}

/// `node_catalog_of_file`: the node catalog of one file.
pub fn node_catalog_of_file(db: &Database, file_path: &str) -> Result<Vec<CatalogNode>, StoreError> {
    let predicate = text_eq("nodes", "file_path", file_path);
    catalog_rows(db.rows().as_ref(), &predicate, None)
}
