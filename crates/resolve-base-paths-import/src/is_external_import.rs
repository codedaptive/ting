//! `is_external_import`: whether a specifier names a package from outside the project.

use super::c_cpp_stdlib_headers::C_CPP_STDLIB_HEADERS;
use super::is_esm_language::is_esm_language;
use resolve_base_model::context::ResolutionContext;
use resolve_base_config::ProjectConfig;
use resolve_base_packages::resolve_workspace_import;
use ::shared_model::Language;

/// Node built-ins an ES module imports bare, that no project file can be.
const BUILTINS: &[&str] = &[
    "fs",
    "path",
    "os",
    "crypto",
    "http",
    "https",
    "url",
    "util",
    "events",
    "stream",
    "child_process",
    "buffer",
];

/// Whether `import_path`, written in a file of `language`, is a package, a built-in or a standard header rather than a
/// project file.
/// Relative specifiers, workspace members (`@scope/ui`, `@scope/ui/widgets`) and specifiers under a project alias
/// prefix are local (a catch-all `"*"` has an empty prefix and proves nothing); every other bare specifier is a
/// package. `from_file` lets a package another package depends on by path (`"shared": "file:../common"`) count as the
/// project's for the files under the manifest that declares it. In C and C++ only a standard library header is
/// external (`stdio.h`, `vector`, and `list.h` read as `list`; import-resolver.ts:1352-1359). Every other language is
/// never external here.
pub fn is_external_import(
    import_path: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    from_file: Option<&str>,
) -> bool {
    if import_path.starts_with('.') {
        return false;
    }
    let member = cfg
        .workspace(ctx)
        .and_then(|ws| resolve_workspace_import(import_path, ws, from_file));
    if member.is_some() {
        return false;
    }
    if matches!(language, Language::C | Language::Cpp) {
        let stem = import_path.strip_suffix(".h").unwrap_or(import_path);
        return C_CPP_STDLIB_HEADERS.contains(&import_path) || C_CPP_STDLIB_HEADERS.contains(&stem);
    }
    if !is_esm_language(language) {
        return false;
    }
    if BUILTINS.contains(&import_path) {
        return true;
    }
    let prefixed = cfg.aliases(ctx).is_some_and(|aliases| {
        aliases
            .patterns
            .iter()
            .any(|p| !p.prefix.is_empty() && import_path.starts_with(&p.prefix))
    });
    if prefixed {
        return false;
    }
    !["@/", "~/", "src/"]
        .iter()
        .any(|local| import_path.starts_with(local))
}
