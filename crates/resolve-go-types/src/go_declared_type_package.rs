//! `go_declared_type_package`: the package directory that declares a Go type as a file spells it.

use resolve_base_model::context::ResolutionContext;

use resolve_go_packages::{go_import_package_dir, go_package_dir};
use resolve_go_memo::GoMemo;

/// The package directory that declares a Go type spelled `raw` in `file_path`: for a bare name (`server`, `*Store`)
/// the file's own package or a package the file dot-imports that declares it (`GoPackages::bare_type_dir`), for a
/// qualified one (`store.Manager`) the imported package when it is a project package (fork `goDeclaredTypePackage`,
/// `src/resolution/name-matcher.ts:25861-25878`). A bare spelling that starts with no identifier is the file's own
/// package. `None` when that can't be told, which leaves resolution as it was.
pub fn go_declared_type_package(
    raw: Option<&str>,
    file_path: &str,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<String> {
    let raw = raw.filter(|raw| !raw.is_empty())?;
    let name: String = raw.chars().filter(|c| !matches!(c, '*' | '&') && !c.is_whitespace()).collect();
    let Some((qualifier, _)) = name.split_once('.') else {
        let ident = name.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(name.as_str(), |end| &name[..end]);
        if ident.is_empty() || ident.starts_with(|c: char| c.is_ascii_digit()) {
            return Some(go_package_dir(file_path));
        }
        return go.packages.bare_type_dir(ctx, ident, file_path);
    };
    go_import_package_dir(ctx, &go.packages, qualifier, file_path).flatten()
}
