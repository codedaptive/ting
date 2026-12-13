use crate::write_node_search_counts;
use fts_tokens::fts_tokens;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use shared::Node;
use store_connection::Database;
use store_connection::SEARCH_COUNTS_PENDING_KEY;
use store_kit::StoreError;
use store_query::query_mapped;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::node_from_row;

/// Delete the `SEARCH_COUNTS_PENDING_KEY` row from `project_metadata` on `rows`; nothing changes when there is none.
/// The delete goes straight to `rows`: inside `Database::write_transaction` it commits with that transaction, and on a
/// store's own rows it moves no revision.
pub fn clear_search_counts_pending(rows: &dyn RowStore) -> Result<(), StoreError> {
    rows.delete("project_metadata", &text_eq("project_metadata", "key", SEARCH_COUNTS_PENDING_KEY))
        .map(|_| ())
        .map_err(StoreError::Kit)
}

/// How many rows of `table` match `predicate` (`IsTrue`: every row) and have a `file_path` not in `shadowed`. The
/// whole count, then each chunk of the shadowed paths' count (`text_in_chunks`, which drops repeated paths)
/// subtracted: a row has one path, so the chunks' rows are disjoint and the difference is exact, and no statement
/// binds every path at once. The counts are separate reads, so a commit between them can make a chunk outnumber
/// what is left; the difference then stops at 0.
pub(crate) fn count_net_of_shadowed(
    rows: &dyn RowStore,
    table: &str,
    predicate: &StoragePredicate,
    shadowed: &[&str],
) -> Result<u64, StoreError> {
    let count = |predicate: &StoragePredicate| rows.count(table, Some(predicate)).map_err(StoreError::Kit);
    let mut net = count(predicate)?;
    for chunk in text_in_chunks(table, "file_path", shadowed) {
        net = net.saturating_sub(count(&StoragePredicate::And(vec![predicate.clone(), chunk]))?);
    }
    Ok(u64::try_from(net).unwrap_or(u64::MAX))
}

/// Delete the `search_lengths` and `search_terms` rows of the node `node_id` on `rows` (the caller's transaction).
/// A node with no count rows deletes nothing.
pub fn delete_node_search_counts(rows: &dyn RowStore, node_id: &str) -> Result<(), StoreError> {
    for table in ["search_lengths", "search_terms"] {
        rows.delete(table, &text_eq(table, "node_id", node_id)).map_err(StoreError::Kit)?;
    }
    Ok(())
}

/// `fill_search_counts`: build every node's BM25 counts from scratch, in one write transaction.
pub fn fill_search_counts(db: &Database) -> Result<(), StoreError> {
    db.require_writer()?;
    db.write_transaction(fill)
}

/// The transaction's work on `rows`.
fn fill(rows: &dyn RowStore) -> Result<(), StoreError> {
    for table in ["search_lengths", "search_terms"] {
        rows.delete(table, &StoragePredicate::IsTrue).map_err(StoreError::Kit)?;
    }
    for node in query_mapped(rows, "nodes", None, &[], None, node_from_row)? {
        write_node_search_counts(rows, &node)?;
    }
    clear_search_counts_pending(rows)
}

/// The FTS5 `unicode61` tokens of the node's `nodes_fts` columns in the fork's order (`id`, `name`,
/// `qualified_name`, `docstring`, `signature`; a missing docstring or signature has none), concatenated. Each
/// column is tokenized on its own, as FTS5 does, so a token never runs across two columns and the count is FTS5's
/// row size. The store's BM25 counts (`search_lengths`, `search_terms`) are built from these.
pub fn node_search_tokens(node: &Node) -> Vec<String> {
    let columns = [
        node.id.as_str(),
        node.name.as_str(),
        node.qualified_name.as_str(),
        node.docstring.as_deref().unwrap_or(""),
        node.signature.as_deref().unwrap_or(""),
    ];
    columns.iter().flat_map(|column| fts_tokens(column).into_iter().map(|token| token.text)).collect()
}
