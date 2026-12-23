use std::path::Path;

use crate::status_facts::frameworks_detected_now;
use crate::RESOLVER_FRAMEWORKS_NOW_KEY;
use ::store::Store;

pub(super) fn recorded_resolver_frameworks(store: &Store, root: &Path) -> Option<(&'static str, String)> {
    let mut paths = store.file_paths().ok()?;
    paths.sort_unstable();
    let mut names = frameworks_detected_now(root, &paths);
    names.sort_unstable();
    Some((RESOLVER_FRAMEWORKS_NOW_KEY, serde_json::Value::from(names).to_string()))
}
