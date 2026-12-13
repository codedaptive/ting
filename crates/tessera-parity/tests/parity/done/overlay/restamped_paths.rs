//! The paths a write touched, from the base db's file stamps before and after it.
use std::collections::{BTreeMap, BTreeSet};

/// The paths in `before` or `after` (path -> (indexed_at, content_hash)) that were added, removed, or whose stamp or
/// hash changed.
pub fn restamped_paths(
    before: &BTreeMap<String, (String, String)>,
    after: &BTreeMap<String, (String, String)>,
) -> BTreeSet<String> {
    before.keys().chain(after.keys()).filter(|path| before.get(*path) != after.get(*path)).cloned().collect()
}
