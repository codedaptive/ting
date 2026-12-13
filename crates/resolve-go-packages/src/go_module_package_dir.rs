//! `go_module_package_dir`: the project directory of a package inside a module.

use crate::go_module::GoModule;

/// The project-relative, `/`-separated directory (`.` for the project root) of the package `import_path` names inside
/// `module`: the module's directory followed by the rest of the import path (fork
/// `src/resolution/go-module.ts:77-81`, `goModulePackageDir`).
pub(crate) fn go_module_package_dir(import_path: &str, module: &GoModule) -> String {
    let rest = if import_path == module.module_path {
        ""
    } else {
        import_path.get(module.module_path.len() + 1..).unwrap_or("")
    };
    let parts: Vec<&str> = module
        .root_dir
        .split('/')
        .chain(rest.split('/'))
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}
