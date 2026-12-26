use std::collections::HashSet;
use std::path::Path;

use super::include_walk::IncludeWalk;
use super::scope_ignores::ScopeIgnores;
use crate::discover::{defaults_only_ignore, include_static_roots, optional_rules, ScanConfig, ScanSkipStats};
use ::shared::FileSource;

pub(in crate::discover) fn collect_included_files_with(
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
    scope: &dyn ScopeIgnores,
    unnamed_held: &mut HashSet<(String, usize)>,
    held: &mut HashSet<String>,
    stats: Option<&mut ScanSkipStats>,
) -> Vec<String> {
    let Some(include) = optional_rules(&config.include) else {
        return Vec::new();
    };
    let mut walk = IncludeWalk {
        files,
        root,
        config,
        scope,
        unnamed_held,
        held,
        stats,
        include,
        exclude: optional_rules(&config.exclude),
        defaults: defaults_only_ignore(),
        visited: HashSet::new(),
        seen: HashSet::new(),
        out: Vec::new(),
    };
    for folder in include_static_roots(&config.include) {
        walk.walk(&root.join(&folder));
    }
    walk.out
}
