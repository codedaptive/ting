//! `go_import_package_dir`: the project directory of the package a Go file imports under a name.

use resolve_base_model::context::ResolutionContext;

use crate::go_packages::GoPackages;

/// The project directory of the package `file` imports as `qualifier`: `None` when the file has no such import,
/// `Some(None)` when the import is not a package of one of the project's modules (fork
/// `src/resolution/name-matcher.ts:25856-25860`, `goImportPackageDir`, whose `undefined` and `null` these are).
pub fn go_import_package_dir(
    ctx: &dyn ResolutionContext,
    packages: &GoPackages,
    qualifier: &str,
    file: &str,
) -> Option<Option<String>> {
    let imports = packages.imports(ctx, file);
    let import = imports.iter().find(|i| i.local_name == qualifier)?;
    Some(packages.package_dir(ctx, &import.source, file))
}
