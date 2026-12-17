use crate::count_net_of_shadowed;
use fts_tokens::node_search_tokens;
use graph_data::SearchTotals;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Node;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use store_connection::Database;
use store_kit::StoreError;
use store_query::projected;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::RowError;
use store_row::SqlValue;

/// `search_totals`: this layer's BM25 collection totals, net of shadowed files.
pub fn search_totals(db: &Database, shadowed: &[&str]) -> Result<SearchTotals, StoreError> {
    crate::require_search_counts(db)?;
    let rows = db.rows();
    let documents = count_net_of_shadowed(rows.as_ref(), "search_lengths", &StoragePredicate::IsTrue, shadowed)?;
    let mut tokens = sum_of_lengths(rows.as_ref(), &StoragePredicate::IsTrue)?;
    for chunk in text_in_chunks("search_lengths", "file_path", shadowed) {
        tokens = tokens.saturating_sub(sum_of_lengths(rows.as_ref(), &chunk)?);
    }
    Ok(SearchTotals { documents, tokens })
}

/// The sum of `length` over the `search_lengths` rows matching `predicate`. A `length` that is not a
/// non-negative integer fails the call: the store writes only token counts there, so it is corruption.
fn sum_of_lengths(rows: &dyn RowStore, predicate: &StoragePredicate) -> Result<u64, StoreError> {
    let mut sum = 0u64;
    for row in projected(rows, "search_lengths", &["length"], predicate)? {
        match row.get("length") {
            Some(SqlValue::Integer(length)) if *length >= 0 => sum += length.unsigned_abs(),
            found => {
                return Err(StoreError::Row(RowError::WrongType {
                    column: "length",
                    expected: "integer",
                    found: found.cloned().unwrap_or(SqlValue::Null),
                }))
            }
        }
    }
    Ok(sum)
}

/// `term_document_counts`: how many of this layer's nodes hold each term, net of shadowed files.
pub fn term_document_counts(
    db: &Database,
    terms: &[&str],
    shadowed: &[&str],
) -> Result<BTreeMap<String, u64>, StoreError> {
    crate::require_search_counts(db)?;
    let rows = db.rows();
    let mut counts = BTreeMap::new();
    for term in terms {
        if counts.contains_key(*term) {
            continue;
        }
        let predicate = text_eq("search_terms", "term", term);
        let count = count_net_of_shadowed(rows.as_ref(), "search_terms", &predicate, shadowed)?;
        counts.insert(term.to_string(), count);
    }
    Ok(counts)
}

/// Insert the node's `search_lengths` row (its token count, repeats included) and one `search_terms` row per
/// distinct token, each with the node's file path, on `rows` (the caller's transaction). The node must have no count
/// rows yet: a stored id's rows are deleted first (`delete_node_search_counts`).
pub fn write_node_search_counts(rows: &dyn RowStore, node: &Node) -> Result<(), StoreError> {
    let tokens = node_search_tokens(node);
    let text = |value: &str| TypedValue::Text(value.to_string());
    let length = i64::try_from(tokens.len()).unwrap_or(i64::MAX);
    rows.insert(
        "search_lengths",
        BTreeMap::from([
            ("node_id".to_string(), text(&node.id)),
            ("file_path".to_string(), text(&node.file_path)),
            ("length".to_string(), TypedValue::Int(length)),
        ]),
    )
    .map_err(StoreError::Kit)?;
    for term in tokens.iter().collect::<BTreeSet<_>>() {
        rows.insert(
            "search_terms",
            BTreeMap::from([
                ("node_id".to_string(), text(&node.id)),
                ("term".to_string(), text(term)),
                ("file_path".to_string(), text(&node.file_path)),
            ]),
        )
        .map_err(StoreError::Kit)?;
    }
    Ok(())
}
