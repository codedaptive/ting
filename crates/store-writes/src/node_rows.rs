use crate::reference_key_rows;
use graph_data::BatchReport;
use graph_data::ReferenceKey;
use persistence_kit::Column;
use persistence_kit::OrderClause;
use persistence_kit::RowStore;
use persistence_kit::StorageError;
use persistence_kit::TypedValue;
use shared_model::Node;
use shared_model::UnresolvedReference;
use std::collections::BTreeMap;
use std::collections::HashMap;
use store_bm25::delete_node_search_counts;
use store_bm25::search_counts_pending;
use store_bm25::write_node_search_counts;
use store_connection::Database;
use store_kit::StoreError;
use store_parking::park_reference_rows;
use store_parking::parked_values;
use store_row::node_to_columns;
use store_row::storage_values;
use store_vocab::insert_name_segments;
use store_vocab::is_segmentable_kind;

/// Insert each node, counting into `report`. A node with an empty id, name or file path is skipped, as the fork's
/// `insertNode` skips it; of several nodes with one id in `nodes`, only the last is stored. A plain insert is tried
/// first, and only an id already in the table is rewritten with an upsert, so the common path pays none of the
/// Kit's upsert pre-read. Each stored node's BM25 counts are written with it (`write_node_search_counts`); a
/// rewritten id's old counts are deleted first (`delete_node_search_counts`), so only the new ones remain. While the
/// counts are pending (`search_counts_pending`, read once per call) neither runs: `Store::fill_search_counts` builds
/// them all later. A stored node of a segmentable kind (`is_segmentable_kind`: not `file` or `import`) also writes
/// its name's segment rows (`insert_name_segments`), a pair already stored kept; a rewritten id's earlier name keeps
/// its rows, which `Store::prune_name_segment_vocab` drops once no node carries it (the fork's `insertNode` and
/// `updateNode`). A skipped node writes nothing. A plain insert writes `row_id` as one above the highest stored
/// (`max_node_row_id`, read once per call), the rowid SQLite gives it, so `row_id` equals the rowid on every row; the
/// upsert leaves `row_id` out, and the rewritten row keeps both. Inside the caller's transaction: a failed insert
/// undoes only itself.
pub fn insert_nodes(rows: &dyn RowStore, nodes: &[Node], report: &mut BatchReport) -> Result<(), StoreError> {
    let last: HashMap<&str, usize> = nodes.iter().enumerate().map(|(i, n)| (n.id.as_str(), i)).collect();
    let counted = !search_counts_pending(rows)?;
    let mut next_row_id = max_node_row_id(rows)? + 1;
    for (index, node) in nodes.iter().enumerate() {
        let empty = node.id.is_empty() || node.name.is_empty() || node.file_path.is_empty();
        if empty || last.get(node.id.as_str()) != Some(&index) {
            report.nodes_skipped += 1;
            continue;
        }
        let mut values = node_values(node)?;
        values.insert("row_id".to_string(), TypedValue::Int(next_row_id));
        match rows.insert("nodes", values) {
            Ok(_) => next_row_id += 1,
            Err(StorageError::DuplicateKey { .. }) => {
                rows.upsert("nodes", node_values(node)?, &["id".to_string()]).map_err(StoreError::Kit)?;
                if counted {
                    delete_node_search_counts(rows, &node.id)?;
                }
            }
            Err(err) => return Err(StoreError::Kit(err)),
        }
        if counted {
            write_node_search_counts(rows, node)?;
        }
        if is_segmentable_kind(node.kind) {
            insert_name_segments(rows, &node.name)?;
        }
        report.nodes += 1;
    }
    Ok(())
}

/// The highest `nodes.row_id`, or 0 when the table has no row or its top row has none: one seek down the unique
/// index on `row_id`. SQLite gives a plain insert the rowid one above the highest, so this plus one is the rowid the
/// next insert gets while every row's `row_id` equals its rowid.
fn max_node_row_id(rows: &dyn RowStore) -> Result<i64, StoreError> {
    let order = [OrderClause::descending(Column::new("nodes", "row_id"))];
    let top = rows.query_projected("nodes", &["row_id"], None, &order, Some(1), None).map_err(StoreError::Kit)?;
    Ok(match top.first().and_then(|row| row.values.get("row_id")) {
        Some(TypedValue::Int(row_id)) => *row_id,
        _ => 0,
    })
}

/// `node_to_columns` plus `name_lower`, the name with ASCII letters lowered (the fork's SQLite `lower()` folds ASCII
/// only).
fn node_values(node: &Node) -> Result<BTreeMap<String, TypedValue>, StoreError> {
    let mut values = storage_values(node_to_columns(node).map_err(StoreError::Row)?);
    values.insert("name_lower".to_string(), TypedValue::Text(node.name.to_ascii_lowercase()));
    Ok(values)
}

/// `park_references`: mark references failed, under the tail a later sync retries them by.
pub fn park_references(db: &Database, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
    db.write_transaction(|rows| park_reference_rows(rows, references))
}

/// Mark matching references as failed and save their retry tails.
pub fn park_references_by_key(db: &Database, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
    db.write_transaction(|rows| {
        let mut changed = 0;
        for key in keys {
            let values = parked_values(&key.reference_name, key.reference_kind);
            changed += rows.update("unresolved_refs", values, &reference_key_rows(key)).map_err(StoreError::Kit)?;
        }
        Ok(changed)
    })
}
