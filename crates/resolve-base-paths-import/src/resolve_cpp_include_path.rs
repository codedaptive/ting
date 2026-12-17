//! `resolve_cpp_include_path`: a C or C++ `#include` found in the project's include directories (fork
//! `resolveCppIncludePath` and `searchCppIncludeDirs`, import-resolver.ts:1864-1899).

use super::extensions_for::extensions_for;
use resolve_base_model::context::ResolutionContext;
use resolve_base_config::ProjectConfig;
use ::shared_model::Language;

/// The first file on disk `import_path` names under an include directory (`ProjectConfig::cpp_include_dirs`, in
/// order): in each directory, the path with each of the language's extensions, then the path as written.
fn search(import_path: &str, language: Language, ctx: &dyn ResolutionContext, cfg: &ProjectConfig) -> Option<String> {
    cfg.cpp_include_dirs(ctx).iter().find_map(|dir| {
        let dir = dir.replace('\\', "/");
        extensions_for(language)
            .iter()
            .map(|ext| format!("{dir}/{import_path}{ext}"))
            .chain(std::iter::once(format!("{dir}/{import_path}")))
            .find(|candidate| ctx.file_exists(candidate))
    })
}

/// The project-relative file a C or C++ `#include` of `import_path` names in the include directories; `None` when
/// none holds it. Remembered per language and path in `cfg`: the search does not depend on the including file, and a
/// project includes one header from hundreds of places.
pub fn resolve_cpp_include_path(
    import_path: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Option<String> {
    cfg.cached_include(language, import_path, || search(import_path, language, ctx, cfg))
}
