//! `is_out_of_repo_import`: whether an import names a package from outside the repository (4fdda779
//! index.ts:880-892, the fork context's `isOutOfRepoImport`).

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_path::{is_esm_language, is_external_import, resolve_import_path};
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::workspace_packages::resolve_workspace_import;
use ::shared::Language;

/// Whether `source`, imported by `from_file`, is a package's: it looks external with path-alias prefixes NOT
/// counted (a catch-all `"*"` alias matches every package), no file the index holds answers it, and the file's
/// `package.json` or an enclosing one declares it. `ResolutionContext` has no `isOutOfRepoImport`, so it is
/// composed here from resolve-base's public parts.
pub fn is_out_of_repo_import(
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    source: &str,
    from_file: &str,
    language: Language,
) -> bool {
    if !external_without_alias_prefixes(ctx, cfg, source, from_file, language) {
        return false;
    }
    let resolved = resolve_import_path(source, from_file, language, ctx, cfg);
    if resolved.is_some_and(|path| ctx.is_indexed_file(&path)) {
        return false;
    }
    cfg.is_declared_package(ctx, source, from_file)
}

/// The fork's `isExternalImport(…, { aliasPrefixes: false, fromFile })` (4fdda779 import-resolver.ts:1280-1320).
/// resolve-base's `is_external_import` always counts alias prefixes; the one answer that differs is a specifier
/// under a prefix, which it calls local where the fork, skipping that test, reads on to its last rule.
fn external_without_alias_prefixes(
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    source: &str,
    from_file: &str,
    language: Language,
) -> bool {
    if is_external_import(source, language, ctx, cfg, Some(from_file)) {
        return true;
    }
    let prefixed = cfg.aliases(ctx).is_some_and(|aliases| {
        aliases
            .patterns
            .iter()
            .any(|p| !p.prefix.is_empty() && source.starts_with(&p.prefix))
    });
    let member = cfg
        .workspace(ctx)
        .and_then(|ws| resolve_workspace_import(source, ws, Some(from_file)));
    prefixed
        && !source.starts_with('.')
        && member.is_none()
        && is_esm_language(language)
        && !["@/", "~/", "src/"].iter().any(|local| source.starts_with(local))
}
