//! `basename_stems`: the fork's `buildBasenameStems` (query-paths.ts).

use regex::Regex;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The lowercased basename stems of the hyphen-named indexed files, stem to paths in index order. A stem drops only
/// the last dot-extension (`a-b.module.scss` → `a-b.module`), so a bare kebab token cannot pin a same-named
/// stylesheet; an extension-less basename (`pre-commit`) is its own stem. Hyphen-free basenames are skipped: a
/// kebab token never equals one.
pub(super) fn basename_stems(indexed_paths: &[String]) -> HashMap<String, Vec<String>> {
    static LAST_EXTENSION: OnceLock<Regex> = OnceLock::new();
    let last_extension = LAST_EXTENSION
        .get_or_init(|| Regex::new(r"\.[A-Za-z][A-Za-z0-9]{0,7}$").expect("valid regex"));
    let mut stems: HashMap<String, Vec<String>> = HashMap::new();
    for p in indexed_paths {
        let basename = slash_basename(p);
        if !basename.contains('-') {
            continue;
        }
        let stem = last_extension.replace(basename, "").to_lowercase();
        if stem.is_empty() {
            continue;
        }
        stems.entry(stem).or_default().push(p.clone());
    }
    stems
}

/// What follows the last `/` or `\` of `path` (all of it when there is neither).
pub(super) fn slash_basename(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}
