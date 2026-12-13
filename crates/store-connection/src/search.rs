use persistence_kit::RowStore;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::Mutex;
use store_kit::StoreError;

/// Store-owned, revision-scoped state. NUL separates names and cannot occur in an indexed name.
/// Full nodes are not retained: only selected hits are rehydrated from the current revision.
pub struct NameSubstringIndex {
    pub hay: String,
    /// Start of each distinct name, followed by the end of the haystack.
    pub starts: Vec<usize>,
    /// Entry numbers grouped by distinct folded name.
    pub groups: Vec<Vec<usize>>,
    /// (id, kind, character length, row id), in kind/file/start-line/id order.
    pub entries: Vec<(String, String, usize, i64)>,
    /// Per kind-list shape: true is kind-index order, false is row id order, None keeps SQL. Behind its own lock,
    /// held only to read or insert a shape: the calibration query runs without it, so readers sharing the index
    /// never wait on each other's calibration here.
    pub orders: Mutex<HashMap<Vec<String>, Option<bool>>>,
}

/// Upsert `SEARCH_COUNTS_PENDING_KEY` = `1` (stamped 0) into `project_metadata` on `rows`; a flag already set stays
/// set. The upsert goes straight to `rows`, outside any write transaction, so no revision moves.
pub(crate) fn mark_search_counts_pending(rows: &dyn RowStore) -> Result<(), StoreError> {
    let values = BTreeMap::from([
        ("key".to_string(), TypedValue::Text(SEARCH_COUNTS_PENDING_KEY.to_string())),
        ("value".to_string(), TypedValue::Text("1".to_string())),
        ("updated_at".to_string(), TypedValue::Int(0)),
    ]);
    rows.upsert("project_metadata", values, &["key".to_string()]).map(|_| ()).map_err(StoreError::Kit)
}

/// Set to `1` by the writer open on a new index file, and by the version 3 migration on an index that already holds
/// nodes (`search_counts_migration`); deleted in the transaction that builds the counts (`Store::fill_search_counts`)
/// and when an overlay is created (`LayeredStore::create`). While it is set, a batch writes no counts
/// (`insert_nodes`) and the count reads refuse to answer (`Database::require_search_counts`).
pub const SEARCH_COUNTS_PENDING_KEY: &str = "search_counts_pending";
