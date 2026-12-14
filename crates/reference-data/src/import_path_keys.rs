//! `import_path_keys`: the names a changed file can satisfy for an import retry.

use std::collections::HashSet;

use super::file_name_stem::file_name_stem;

/// The last two slash-separated segments, folder before file, each raw name followed by its stem, with repeats
/// dropped in insertion order (the fork's `importPathKeys`). This deliberately neither normalizes the path nor
/// trims trailing slashes or empty segments: `a/` gives `["a", ""]`.
pub fn import_path_keys(file_path: &str) -> Vec<String> {
    let parts: Vec<_> = file_path.split('/').collect();
    let mut seen = HashSet::new();
    let mut keys = Vec::new();
    for name in &parts[parts.len().saturating_sub(2)..] {
        for key in [*name, file_name_stem(name)] {
            if seen.insert(key) {
                keys.push(key.to_owned());
            }
        }
    }
    keys
}
