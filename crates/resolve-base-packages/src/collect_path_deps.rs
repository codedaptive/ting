//! `collect_path_deps`: walk the project for manifests that depend on a directory by path.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::path_deps::PathDeps;
use super::read_ohpm_file_deps::read_npm_path_deps;
use super::read_ohpm_file_deps::read_ohpm_file_deps;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::escapes_root;
use resolve_base_paths::join_path;

const WALK_MAX_DEPTH: usize = 6;
const WALK_DIR_BUDGET: usize = 8000;
const SKIP_DIRS: [&str; 8] = [
    "node_modules",
    "oh_modules",
    ".git",
    ".hvigor",
    ".preview",
    "build",
    "dist",
    "out",
];

fn in_node_modules(path: &str) -> bool {
    path.split('/').any(|segment| segment == "node_modules")
}

fn npm_deps(ctx: &dyn ResolutionContext, dir: &str) -> BTreeMap<String, String> {
    let mut deps = BTreeMap::new();
    for (name, target) in read_npm_path_deps(ctx, &join_path(dir, "package.json")) {
        if target.starts_with('/') {
            continue;
        }
        let target_dir = join_path(dir, &target);
        let usable =
            !target_dir.is_empty() && !escapes_root(&target_dir) && !in_node_modules(&target_dir);
        if usable && ctx.is_directory(&target_dir) {
            deps.insert(name, target_dir);
        }
    }
    deps
}

/// Breadth-first, to depth 6 and 8000 directories, pruning dot-folders and build or dependency folders. An
/// `oh-package.json5`'s `file:` dependencies become ohpm members; a name declared with DIFFERENT target directories in
/// different manifests is ambiguous and dropped entirely (a missing edge beats a wrong cross-module link). Every
/// package.json's `file:`, `link:` and `portal:` dependencies are kept by the manifest's directory, only when the
/// target is a directory of the project other than the root, and not under `node_modules`.
pub(super) fn collect_path_deps(ctx: &dyn ResolutionContext) -> PathDeps {
    let mut found = PathDeps::default();
    let mut ambiguous: BTreeSet<String> = BTreeSet::new();
    let mut queue: VecDeque<(String, usize)> = VecDeque::from([(String::new(), 0)]);
    let mut visited = 0;
    while let Some((dir, depth)) = queue.pop_front() {
        visited += 1;
        if visited > WALK_DIR_BUDGET {
            break;
        }
        if depth < WALK_MAX_DEPTH {
            for name in ctx.list_directories(&dir) {
                if !name.starts_with('.') && !SKIP_DIRS.contains(&name.as_str()) {
                    queue.push_back((join_path(&dir, &name), depth + 1));
                }
            }
        }
        let deps = npm_deps(ctx, &dir);
        if !deps.is_empty() {
            found.npm.insert(dir.clone(), deps);
        }
        for (name, target) in read_ohpm_file_deps(ctx, &join_path(&dir, "oh-package.json5")) {
            let target_dir = join_path(&dir, &target);
            if target.starts_with('/') || escapes_root(&target_dir) {
                continue;
            }
            match found.ohpm.get(&name) {
                None if !ambiguous.contains(&name) => {
                    found.ohpm.insert(name, target_dir);
                }
                Some(existing) if *existing != target_dir => {
                    found.ohpm.remove(&name);
                    ambiguous.insert(name);
                }
                _ => {}
            }
        }
    }
    found
}
