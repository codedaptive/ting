//! First-party paths to force into discovery despite `.gitignore`.

use std::path::Path;

use crate::load_parsed_config::load_parsed_config;

/// Owned, trimmed `include` patterns, mtime-cached. Missing or invalid config forces nothing in.
/// Discovery still applies built-in exclusions and explicit `exclude` patterns.
pub fn load_include_patterns(root: &Path) -> Vec<String> {
    load_parsed_config(root).scan.include
}

/// Owned, trimmed `exclude` patterns, mtime-cached. Missing or invalid config excludes nothing extra.
pub fn load_exclude_patterns(root: &Path) -> Vec<String> {
    load_parsed_config(root).scan.exclude
}

/// Owned, trimmed `includeIgnored` patterns, mtime-cached. Empty means ignored embedded repos stay out.
pub fn load_include_ignored_patterns(root: &Path) -> Vec<String> {
    load_parsed_config(root).scan.include_ignored
}

/// Owned, trimmed `deprioritize` patterns, mtime-cached. Missing or invalid config returns no patterns.
/// These settings are for ranking consumers; this loader neither ranks nor excludes files.
pub fn load_deprioritize_patterns(root: &Path) -> Vec<String> {
    load_parsed_config(root).deprioritize
}
