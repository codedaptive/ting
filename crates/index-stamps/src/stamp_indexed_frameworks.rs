//! `stamp_indexed_frameworks`: the frameworks a full index ran with, as it leaves them in the store's metadata.

use index_status::{FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};

/// The fork's `stampIndexedFrameworks` (`4fdda779`, `src/index.ts`:1043-1051): three writes through `write`, in
/// order: `FRAMEWORKS_AT_INDEX_KEY` = `extracted` as a sorted JSON array, `FRAMEWORKS_SINCE_INDEX_KEY` = "" (none has
/// come or gone since), and `RESOLVER_FRAMEWORKS_AT_INDEX_KEY` = `resolver` as a sorted JSON array.
pub(crate) fn stamp_indexed_frameworks(extracted: &[String], resolver: &[String], write: &mut dyn FnMut(&str, &str)) {
    write(FRAMEWORKS_AT_INDEX_KEY, &sorted_json(extracted));
    write(FRAMEWORKS_SINCE_INDEX_KEY, "");
    write(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, &sorted_json(resolver));
}

/// `JSON.stringify([...names].sort())`: the names in byte order (JS's default sort on ASCII names), no spaces.
fn sorted_json(names: &[String]) -> String {
    let mut sorted = names.to_vec();
    sorted.sort();
    serde_json::Value::from(sorted).to_string()
}
