//! `resolve_from_own_config`: a bare specifier a package name looks like, read through the importing app's config.

use super::extensions_for::extensions_for;
use super::own_config_candidates::own_config_candidates;
use super::try_with_extensions::try_with_extensions;
use resolve_base_model::context::ResolutionContext;
use resolve_base_config::ProjectConfig;
use ::shared_model::Language;

/// A specifier `is_external_import` takes for a package, resolved through the importing app's tsconfig or jsconfig as
/// tsc and a paths-aware bundler resolve it: the most specific `paths` pattern (a catch-all `"*": ["./src/*"]`, an alias
/// only a nested app declares), then `baseUrl`. Only an indexed file binds: `file_exists` also answers for
/// `node_modules`. A package the file's manifest or an enclosing one declares, or a Node built-in, never binds to a
/// project module (`lodash` stays lodash beside a `src/lodash/`), only to a declaration file the project keeps for it:
/// `legacy-widgets` under `"*": ["./typings/*"]` is `typings/legacy-widgets.d.ts`.
pub fn resolve_from_own_config(
    import_path: &str,
    from_file: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Option<String> {
    let candidates = own_config_candidates(import_path, from_file, language, ctx, cfg)?;
    if cfg.is_declared_package(ctx, import_path, from_file) {
        if !extensions_for(language).contains(&".d.ts") {
            return None;
        }
        return candidates
            .iter()
            .map(|candidate| format!("{candidate}.d.ts"))
            .find(|declarations| {
                ctx.file_exists(declarations) && ctx.is_indexed_file(declarations)
            });
    }
    candidates
        .iter()
        .filter_map(|candidate| try_with_extensions(candidate, language, ctx))
        .find(|hit| ctx.is_indexed_file(hit))
}
