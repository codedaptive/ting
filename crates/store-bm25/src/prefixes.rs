use crate::count_net_of_shadowed;
use persistence_kit::Column;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use store_connection::Database;
use store_connection::SEARCH_COUNTS_PENDING_KEY;
use store_kit::StoreError;
use store_query::projected;
use store_query::text_column;
use store_query::text_eq;

/// `prefix_document_counts`: how many of this layer's nodes hold a token with each prefix.
pub fn prefix_document_counts(
    db: &Database,
    prefixes: &[&str],
    shadowed: &[&str],
) -> Result<BTreeMap<String, u64>, StoreError> {
    crate::require_search_counts(db)?;
    let rows = db.rows();
    let hidden: HashSet<&str> = shadowed.iter().copied().collect();
    let mut counts = BTreeMap::new();
    for prefix in prefixes {
        if counts.contains_key(*prefix) {
            continue;
        }
        let count = if prefix.is_empty() {
            let any_token = StoragePredicate::Gt(Column::new("search_lengths", "length"), TypedValue::Int(0));
            count_net_of_shadowed(rows.as_ref(), "search_lengths", &any_token, shadowed)?
        } else {
            visible_nodes_with_prefix(rows.as_ref(), prefix, &hidden)?
        };
        counts.insert(prefix.to_string(), count);
    }
    Ok(counts)
}

/// How many distinct nodes have a `search_terms` row in `prefix_range(prefix)` with a file not in `hidden`.
fn visible_nodes_with_prefix(rows: &dyn RowStore, prefix: &str, hidden: &HashSet<&str>) -> Result<u64, StoreError> {
    let mut nodes = BTreeSet::new();
    for row in projected(rows, "search_terms", &["node_id", "file_path"], &prefix_range(prefix))? {
        if !hidden.contains(text_column(&row, "file_path")?) {
            nodes.insert(text_column(&row, "node_id")?.to_string());
        }
    }
    Ok(u64::try_from(nodes.len()).unwrap_or(u64::MAX))
}

/// `search_terms.term >= prefix AND term < prefix_upper_bound(prefix)`, without the upper end when it has none.
fn prefix_range(prefix: &str) -> StoragePredicate {
    let term = || Column::new("search_terms", "term");
    let lower = StoragePredicate::Gte(term(), TypedValue::Text(prefix.to_string()));
    match prefix_upper_bound(prefix) {
        Some(upper) => StoragePredicate::And(vec![lower, StoragePredicate::Lt(term(), TypedValue::Text(upper))]),
        None => lower,
    }
}

/// The exclusive upper end of the range `[prefix, upper)` that holds exactly the strings starting with `prefix`
/// in SQLite's BINARY order (UTF-8 bytes, which is code point order): `prefix` without its trailing U+10FFFF
/// characters, with its last character replaced by the next Unicode scalar value (U+D7FF steps over the surrogates
/// to U+E000). `None` when nothing is left, so the range has no upper end. A range, not `LIKE`: SQLite's `LIKE`
/// folds ASCII case and cannot seek an index.
pub fn prefix_upper_bound(prefix: &str) -> Option<String> {
    let mut upper: Vec<char> = prefix.trim_end_matches('\u{10FFFF}').chars().collect();
    let last = upper.pop()?;
    upper.push(char::from_u32(u32::from(last) + 1).unwrap_or('\u{E000}'));
    Some(upper.into_iter().collect())
}

/// `require_search_counts`: refuse a count read while the BM25 counts are not built.
pub fn require_search_counts(db: &Database) -> Result<(), StoreError> {
    if !search_counts_pending(db.rows().as_ref())? {
        return Ok(());
    }
    Err(StoreError::Unreadable {
        path: db.path.clone(),
        reason: "the BM25 search counts are not built yet: Store::fill_search_counts builds them".into(),
    })
}

/// `true` while `rows` holds a `SEARCH_COUNTS_PENDING_KEY` row in `project_metadata`, whatever its value. One
/// primary-key read.
pub fn search_counts_pending(rows: &dyn RowStore) -> Result<bool, StoreError> {
    let predicate = text_eq("project_metadata", "key", SEARCH_COUNTS_PENDING_KEY);
    let found = rows
        .query_projected("project_metadata", &["key"], Some(&predicate), &[], Some(1), None)
        .map_err(StoreError::Kit)?;
    Ok(!found.is_empty())
}
