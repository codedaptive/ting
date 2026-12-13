use persistence_kit::RowStore;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use store_kit::StoreError;
use store_query::text_eq;
use store_row::RowError;

/// Milliseconds since the epoch, the `updated_at` `Store::set_metadata` takes; 0 for a clock set before the epoch.
/// An overlay stamps its pin and layer kind with it, and `Store::with_cold_build` its incomplete mark. Only the
/// stamp reads it: the pin and the layer kind are the values, never the time they were set.
pub fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Set the counter under `key` to one more than it is, or, when it has never been written, to the clock in
/// microseconds since the epoch (at least 1); returns the new value. One read (`read_counter`, so an unreadable
/// value fails and is left as it is) and one upsert of a `project_metadata` row (the Kit's upsert adds a pre-read
/// of the same row).
///
/// Why the clock and not 1: a discarded index rebuilt from nothing would otherwise count 1, 2, ... again and could
/// reach a value a search sidecar recorded for the old index. Each write transaction takes well over a
/// microsecond, so a rebuild starts above every value the old index reached, unless the clock went back.
pub fn bump_counter(rows: &dyn RowStore, key: &str) -> Result<u64, StoreError> {
    let now = now_micros();
    let next = match read_counter(rows, key)? {
        Some(current) => current.saturating_add(1),
        None => now.max(1),
    };
    let values = BTreeMap::from([
        ("key".to_string(), TypedValue::Text(key.to_string())),
        ("value".to_string(), TypedValue::Text(next.to_string())),
        ("updated_at".to_string(), TypedValue::Int(i64::try_from(now / 1_000).unwrap_or(i64::MAX))),
    ]);
    rows.upsert("project_metadata", values, &["key".to_string()]).map_err(StoreError::Kit)?;
    Ok(next)
}

/// Microseconds since the epoch; 0 for a clock set before it.
fn now_micros() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

/// `bump_counter` on `REVISION_KEY`: one more than the stored value, or the clock in microseconds on a store with
/// none yet; returns the new value.
///
/// Called by `Database::write_transaction` after the work succeeded and before `COMMIT`: a rolled-back or failed
/// commit takes the new value with it.
pub fn bump_revision(rows: &dyn RowStore) -> Result<u64, StoreError> {
    bump_counter(rows, REVISION_KEY)
}

/// The key of the content revision counter (`Store::content_revision`). The store writes it inside a write
/// transaction whose work changed an index row (`Database::write_transaction`); no fork key has this name. A caller's
/// `set_metadata` under it would be read as the counter.
pub const CONTENT_REVISION_KEY: &str = "content_revision";

/// The counter under `key` on `rows`, or `None` when it has never been written. One read of the metadata table's
/// primary key. A value that is not a decimal `u64` is `RowError::UnknownValue`: the store wrote it, so text it
/// cannot read is corruption, not a value to start over from.
pub fn read_counter(rows: &dyn RowStore, key: &str) -> Result<Option<u64>, StoreError> {
    let predicate = text_eq("project_metadata", "key", key);
    let found = rows
        .query_projected("project_metadata", &["value"], Some(&predicate), &[], Some(1), None)
        .map_err(StoreError::Kit)?;
    let Some(row) = found.into_iter().next() else {
        return Ok(None);
    };
    let unreadable = |value: String| StoreError::Row(RowError::UnknownValue { column: "value", value });
    match row.get("value") {
        Some(TypedValue::Text(text)) => text.parse().map(Some).map_err(|_| unreadable(text.clone())),
        other => Err(unreadable(format!("{other:?}"))),
    }
}

/// The counter under `REVISION_KEY` on `rows`, or `None` when no write transaction has committed yet: `read_counter`
/// on that key, so an unreadable value is `RowError::UnknownValue`.
pub fn read_revision(rows: &dyn RowStore) -> Result<Option<u64>, StoreError> {
    read_counter(rows, REVISION_KEY)
}

/// The key of the revision counter (`Store::revision`). The store writes it inside each write transaction
/// (`bump_revision`); no fork key has this name. A caller's `set_metadata` under it would be read as the counter.
pub const REVISION_KEY: &str = "revision";
