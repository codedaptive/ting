//! `is_index_stale`: whether the index was built by an older extraction.

/// The fork's `isIndexStale` (`4fdda779`, `src/index.ts`:2211-2215): false with no index yet (`last_indexed_at` is
/// `None`); otherwise true when the extraction stamp is absent or older than `current`.
pub(crate) fn is_index_stale(last_indexed_at: Option<i64>, extraction_version: Option<i64>, current: u32) -> bool {
    last_indexed_at.is_some() && extraction_version.is_none_or(|version| version < i64::from(current))
}
