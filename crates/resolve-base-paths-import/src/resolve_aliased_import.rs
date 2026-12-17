//! `resolve_aliased_import`: a non-relative specifier read through aliases, workspace packages and conventions.

use super::built_source_of::built_source_of;
use super::declared_workspace_entry::declared_workspace_entry;
use super::try_with_extensions::try_with_extensions;
use resolve_base_model::context::ResolutionContext;
use resolve_base_aliases::apply_aliases;
use resolve_base_config::ProjectConfig;
use resolve_base_packages::workspace_targets_of;
use ::shared_model::Language;

/// Conventional aliases tried when the project declares none that fits: the specifier's prefix and what replaces it.
const CONVENTIONAL_ALIASES: &[(&str, &str)] = &[
    ("@/", "src/"),
    ("~/", "src/"),
    ("@src/", "src/"),
    ("src/", "src/"),
    ("@app/", "app/"),
    ("app/", "app/"),
];

/// Tries, in order: the `paths` of the tsconfig nearest the importing file, then the root's (each pattern's targets
/// with the language's suffixes); the workspace package the specifier names (its declared entry, else the member's
/// directory, else that directory's source when only a local build of it is on disk); the conventional aliases; the
/// specifier as a path from the root.
pub fn resolve_aliased_import(
    import_path: &str,
    from_file: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Option<String> {
    let nearest = cfg.nearest_aliases(ctx, from_file);
    let maps = [nearest.as_deref(), cfg.aliases(ctx)];
    for map in maps.into_iter().flatten() {
        let hit = apply_aliases(import_path, map)
            .iter()
            .find_map(|candidate| try_with_extensions(candidate, language, ctx));
        if hit.is_some() {
            return hit;
        }
    }
    if let Some(targets) = cfg
        .workspace(ctx)
        .and_then(|ws| workspace_targets_of(import_path, ws, Some(from_file)))
    {
        if let Some(declared) = declared_workspace_entry(&targets, language, ctx) {
            return Some(declared);
        }
        let direct = try_with_extensions(&targets.directory, language, ctx);
        if direct
            .as_deref()
            .is_some_and(|file| ctx.is_indexed_file(file))
        {
            return direct;
        }
        if let Some(built) =
            built_source_of(&targets.directory, &targets.package_dir, language, ctx)
        {
            return Some(built);
        }
        if direct.is_some() {
            return direct;
        }
    }
    for (alias, replacement) in CONVENTIONAL_ALIASES {
        if let Some(rest) = import_path.strip_prefix(alias) {
            if let Some(hit) = try_with_extensions(&format!("{replacement}{rest}"), language, ctx) {
                return Some(hit);
            }
        }
    }
    try_with_extensions(import_path, language, ctx)
}
