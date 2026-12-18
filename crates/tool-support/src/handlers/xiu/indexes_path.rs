use ::shared::GitignoreRules;
use ::source_files::{build_scope_ignore, is_source_file, load_scan_config, would_index, IndexAnswer};
use std::path::Path;

/// What the Xiu answers say of a file `indexes_path` rejects (server spec rule 35). The words cover each reason the
/// predicate can reject a file for, so they live beside it and change with it.
pub const NOT_INDEXED: &str =
    "Ting does not index this file: it is ignored, excluded, or not in a language Ting parses.";

pub fn indexes_path(root: &Path, rel: &str) -> bool {
    let config = load_scan_config(root);
    if !root.join(rel).is_file() {
        return is_source_file(rel, Some(&config.overrides), Some(root))
            && !build_scope_ignore(root, &config, None).ignores(rel)
            && !nested_ignore(root, rel, &config.include);
    }
    would_index(root, Path::new(rel), &config) == IndexAnswer::Indexed
}

fn nested_ignore(root: &Path, rel: &str, include: &[String]) -> bool {
    if !include.is_empty() && GitignoreRules::from_lines(include).ignores(rel) {
        return false;
    }
    let mut folder = root.to_path_buf();
    let mut remaining = rel;
    while let Some((name, rest)) = remaining.split_once('/') {
        folder.push(name);
        let lines = gitignore_lines(&folder.join(".gitignore"));
        if !lines.is_empty() && GitignoreRules::from_lines(&lines).ignores(rest) {
            return true;
        }
        remaining = rest;
    }
    false
}

fn gitignore_lines(path: &Path) -> Vec<String> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    if bytes.contains(&0) || !::source_files::is_valid_utf8(&bytes) {
        return Vec::new();
    }
    String::from_utf8_lossy(&bytes).lines().map(str::to_string).collect()
}
