use std::path::Path;

use crate::discover::{
    build_default_ignore_with, defaults_only_ignore, discover_embedded_repo_roots_with, include_static_roots,
    optional_rules, ScanConfig, ScopeIgnore,
};
use ::shared::FileSource;
use ccvcslib::Vcs;

pub(in crate::discover) fn build_scope_ignore_listed(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
    embedded_roots: Option<&[String]>,
    git_ignored_dirs: Vec<String>,
) -> ScopeIgnore {
    let roots = embedded_roots.map_or_else(|| discover_embedded_repo_roots_with(vcs, files, root, config), <[String]>::to_vec);
    let mut embedded: Vec<(String, _)> =
        roots.into_iter().map(|rel| (rel.clone(), build_default_ignore_with(vcs, files, &root.join(&rel)))).collect();
    embedded.sort_by_key(|(rel, _)| std::cmp::Reverse(rel.len()));
    let include = optional_rules(&config.include);
    let include_roots = if include.is_some() { include_static_roots(&config.include) } else { Vec::new() };
    ScopeIgnore {
        root_matcher: build_default_ignore_with(vcs, files, root),
        embedded,
        defaults: defaults_only_ignore(),
        exclude: optional_rules(&config.exclude),
        include,
        include_roots,
        git_ignored_dirs: git_ignored_dirs.into_iter().collect(),
    }
}
