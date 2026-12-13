//! `load_nearest_aliases`: the aliases of the config nearest a file.

use super::alias_map::AliasMap;
use super::load_project_aliases::load_project_aliases;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::dir_of;
use resolve_base_paths::join_path;

/// The aliases of the tsconfig/jsconfig nearest `from_file` below the project root that declares `paths` or `baseUrl`
/// (a monorepo app's own `@/*`, a nested Vite app's `"baseUrl": "src"`), or `None`. Walks from the file's directory up
/// to, not including, the root; only a `tsconfig.json` or `jsconfig.json` in a directory makes it a candidate.
pub fn load_nearest_aliases(ctx: &dyn ResolutionContext, from_file: &str) -> Option<AliasMap> {
    let mut dir = dir_of(from_file);
    while !dir.is_empty() {
        let has_config = ["tsconfig.json", "jsconfig.json"]
            .iter()
            .any(|n| ctx.file_exists(&join_path(dir, n)));
        if has_config {
            if let Some(aliases) = load_project_aliases(ctx, dir) {
                return Some(aliases);
            }
        }
        dir = dir_of(dir);
    }
    None
}
