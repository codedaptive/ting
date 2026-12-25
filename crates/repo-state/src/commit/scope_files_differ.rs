use std::collections::BTreeMap;

use ::source_files::PROJECT_CONFIG_FILENAME;

pub fn scope_files_differ(commit: &BTreeMap<String, String>, parent: &BTreeMap<String, String>) -> bool {
    [PROJECT_CONFIG_FILENAME, ".gitignore"].into_iter().any(|name| commit.get(name) != parent.get(name))
}
