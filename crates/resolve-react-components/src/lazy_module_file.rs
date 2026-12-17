//! `lazy_module_file`: the file a lazily loaded module is (4fdda779 frameworks/react.ts:474-483).

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_paths_import::resolve_import_path;
use ::resolve_base_config::ProjectConfig;
use ::shared_model::Language;

use resolve_react_bindings::script_language;

/// `spec` resolved from `from_file` by the extensions that file's own imports resolve with (`./MainLayout` is
/// `MainLayout/index.jsx` from a `.jsx` file), else by TypeScript's.
pub(crate) fn lazy_module_file(
    spec: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Option<String> {
    let language = script_language(from_file);
    resolve_import_path(spec, from_file, language, ctx, cfg).or_else(|| {
        (language != Language::Typescript)
            .then(|| resolve_import_path(spec, from_file, Language::Typescript, ctx, cfg))
            .flatten()
    })
}
