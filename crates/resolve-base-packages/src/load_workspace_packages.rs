//! `load_workspace_packages`: the packages of a monorepo.

use std::collections::BTreeSet;

use super::collect_path_deps::collect_path_deps;
use super::expand_workspace_glob::expand_workspace_glob;
use super::read_ohpm_file_deps::read_ohpm_main;
use super::read_package_entries::read_package_entries;
use super::read_package_entries::read_package_name;
use super::read_workspace_globs::read_workspace_globs;
use super::glob_step::workspace_glob_matches;
use super::package_entries::WorkspacePackages;
use resolve_base_model::context::ResolutionContext;

/// Loads the workspace member packages: the globs of `workspaces` and `pnpm-workspace.yaml` (a negated glob leaves out
/// what it matches, wherever it is listed; the first declaration of a name wins), then ohpm `file:` dependencies
/// (members with their manifest's `main` as entry), then the root package.json's path dependencies. Path
/// dependencies of other manifests stay scoped to the files under them. `None` when the project declares none of these,
/// so a single-package repo pays nothing.
pub fn load_workspace_packages(ctx: &dyn ResolutionContext) -> Option<WorkspacePackages> {
    let mut ws = WorkspacePackages::default();
    let patterns = read_workspace_globs(ctx);
    let excluded: Vec<&str> = patterns
        .iter()
        .filter_map(|p| p.strip_prefix('!'))
        .collect();
    for pattern in patterns.iter().filter(|p| !p.starts_with('!')) {
        for dir in expand_workspace_glob(ctx, pattern) {
            if excluded.iter().any(|x| workspace_glob_matches(x, &dir)) {
                continue;
            }
            if let Some(name) = read_package_name(ctx, &dir) {
                ws.by_name.entry(name).or_insert(dir);
            }
        }
    }
    let mut deps = collect_path_deps(ctx);
    for (name, dir) in deps.ohpm {
        if ws.by_name.contains_key(&name) {
            continue;
        }
        if let Some(entry) = read_ohpm_main(ctx, &dir) {
            ws.entry_by_name.insert(name.clone(), entry);
        }
        ws.by_name.insert(name, dir);
    }
    for (name, dir) in deps.npm.remove("").unwrap_or_default() {
        ws.by_name.entry(name).or_insert(dir);
    }
    if ws.by_name.is_empty() && deps.npm.is_empty() {
        return None;
    }
    let mut package_dirs: BTreeSet<&String> = ws.by_name.values().collect();
    package_dirs.extend(deps.npm.values().flat_map(|names| names.values()));
    let entries = package_dirs
        .into_iter()
        .filter_map(|dir| Some((dir.clone(), read_package_entries(ctx, dir)?)));
    ws.entries_by_dir = entries.collect();
    ws.scoped_by_name = deps.npm;
    Some(ws)
}
