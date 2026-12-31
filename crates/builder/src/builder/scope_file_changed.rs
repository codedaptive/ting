use std::collections::BTreeMap;

use ::store::location::DEFAULT_INDEX_DIR;
use ::watcher::is_scope_file;

pub(super) fn scope_file_changed(parent: &BTreeMap<String, String>, commit: &BTreeMap<String, String>) -> bool {
    parent
        .keys()
        .chain(commit.keys())
        .filter(|path| parent.get(*path) != commit.get(*path))
        .any(|path| is_scope_file(path, DEFAULT_INDEX_DIR))
}
