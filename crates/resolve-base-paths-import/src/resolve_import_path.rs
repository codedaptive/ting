//! `resolve_import_path`: the project file an import specifier names.

use super::is_esm_language::is_esm_language;
use super::is_external_import::is_external_import;
use super::resolve_aliased_import::resolve_aliased_import;
use super::resolve_cpp_include_path::resolve_cpp_include_path;
use super::resolve_from_own_config::resolve_from_own_config;
use super::resolve_relative_import::resolve_relative_import;
use resolve_base_model::context::ResolutionContext;
use resolve_base_config::ProjectConfig;
use ::shared_model::Language;

/// The project-relative file `import_path`, written in `from_file`, names; `None` for a package from outside the
/// project and for a specifier no file answers. A specifier that looks like a package may still name a file through
/// the importing app's own config (`baseUrl`, a catch-all `paths`). Relative specifiers are read from the importing
/// file's folder; the rest through aliases, workspace packages and conventions, and for C and C++ last through the
/// include directories (import-resolver.ts:434-483).
///
/// The ES-module family (TypeScript, JavaScript, TSX, JSX, ArkTS, Svelte, Vue, Astro), C and C++ are resolved here;
/// every other language returns `None` (a Python module resolves through `resolve_python_module`, and a Lua or Luau
/// `require` through `lua_require_file`, not here). Not cached: `JsImportResolver` memoizes it.
pub fn resolve_import_path(
    import_path: &str,
    from_file: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Option<String> {
    let c_family = matches!(language, Language::C | Language::Cpp);
    if !is_esm_language(language) && !c_family {
        return None;
    }
    if is_external_import(import_path, language, ctx, cfg, Some(from_file)) {
        return resolve_from_own_config(import_path, from_file, language, ctx, cfg);
    }
    if import_path.starts_with('.') {
        return resolve_relative_import(import_path, from_file, language, ctx);
    }
    let aliased = resolve_aliased_import(import_path, from_file, language, ctx, cfg);
    if aliased.is_some() || !c_family {
        return aliased;
    }
    resolve_cpp_include_path(import_path, language, ctx, cfg)
}
