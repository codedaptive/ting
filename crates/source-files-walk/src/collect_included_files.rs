//! `collect_included_files`: the source files a project's `include` list forces into the index.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use source_files_ignore::defaults_only_ignore;
use ::shared::GitignoreRules;
use source_files_paths::include_static_roots;
use source_files_paths::is_index_folder;
use source_files_ignore::optional_rules;
use source_files_paths::relative_path;
use source_files_ignore::DefaultIgnore;
use source_files_paths::ScanConfig;
use source_files_language::is_source_file;

/// The fork's `collectIncludedFilesForRoot` and `collectIncludedFiles`. `git ls-files` never lists gitignored files,
/// so the folders the `include` patterns name (`include_static_roots`) are walked directly. A file is collected when
/// it matches `include`, is not hit by `exclude` (which always wins), is a source file, and is not under a built-in
/// default-ignored folder, `.git` or the index folders `config.index_folder` names. `.gitignore` is deliberately not
/// consulted: overriding it is the point. Symlinks are followed, each real folder once. Empty when nothing is included.
pub fn collect_included_files(root: &Path, config: &ScanConfig) -> Vec<String> {
    let Some(include) = optional_rules(&config.include) else {
        return Vec::new();
    };
    let mut walk = IncludeWalk {
        root,
        config,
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

struct IncludeWalk<'a> {
    root: &'a Path,
    config: &'a ScanConfig,
    include: GitignoreRules,
    exclude: Option<GitignoreRules>,
    defaults: DefaultIgnore,
    visited: HashSet<PathBuf>,
    seen: HashSet<String>,
    out: Vec<String>,
}

impl IncludeWalk<'_> {
    fn walk(&mut self, dir: &Path) {
        // The real folder, so a symlink cycle is walked once.
        let Ok(real) = fs::canonicalize(dir) else {
            return;
        };
        if !self.visited.insert(real) {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == ".git" || is_index_folder(&name, &self.config.index_folder) {
                continue;
            }
            let abs = entry.path();
            let Some(rel) = relative_path(self.root, &abs) else {
                continue;
            };
            // Symlinks are followed: a broken one is skipped.
            let Ok(metadata) = fs::metadata(&abs) else {
                continue;
            };
            if metadata.is_dir() {
                let folder = format!("{rel}/");
                if !self.defaults.ignores(&folder) && !self.excluded(&folder) {
                    self.walk(&abs);
                }
            } else if !self.defaults.ignores(&rel)
                && self.include.ignores(&rel)
                && !self.excluded(&rel)
                && is_source_file(&rel, Some(&self.config.overrides), Some(self.root))
                && self.seen.insert(rel.clone())
            {
                self.out.push(rel);
            }
        }
    }

    fn excluded(&self, rel: &str) -> bool {
        self.exclude.as_ref().is_some_and(|rules| rules.ignores(rel))
    }
}
