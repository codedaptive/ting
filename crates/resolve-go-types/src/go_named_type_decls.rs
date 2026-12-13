//! `go_named_type_decls`: the project declarations a named Go type means.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_go_packages::{go_import_package_dir, go_package_types};
use resolve_go_memo::GoMemo;
use crate::is_go_builtin_field_type::is_go_builtin_field_type;
use crate::is_go_outside_package::is_go_outside_package;
use resolve_go_memo::GoTypeRef;
use crate::go_type_text::GoTypeText;

/// `Item`, `model.Item`, each perhaps with type arguments.
static NAMED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^([A-Za-z_][A-Za-z0-9_]*)(?:\.([A-Za-z_][A-Za-z0-9_]*))?(?:\[[\s\S]*\])?$").ok()
});

/// The project declarations a named Go type means (`Item` in the package of the file it is written in or one it
/// dot-imports, `model.Item` in the package the import names) with its name and package directory (fork
/// `goNamedTypeDecls`, `src/resolution/name-matcher.ts:27102-27130`). `Some(None)` for a predeclared type or one of
/// a package outside the project's modules; `None` when that can't be told: a type parameter, a name no package
/// declares (a type declared in a function, a file the index lacks), an import the index doesn't know.
pub fn go_named_type_decls(
    t: &GoTypeText,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<(GoTypeRef, Vec<Node>)>> {
    let m = NAMED.as_ref()?.captures(&t.text)?;
    let first = &m[1];
    let (name, dir) = match m.get(2) {
        None => {
            if t.params.as_ref().is_some_and(|p| p.contains_key(first)) {
                return None;
            }
            if is_go_builtin_field_type(first) {
                return Some(None);
            }
            let Some(dir) = go.packages.bare_type_dir(ctx, first, &t.file) else { return Some(None) };
            (first, dir)
        }
        Some(second) => match go_import_package_dir(ctx, &go.packages, first, &t.file)? {
            Some(dir) => (second.as_str(), dir),
            None => return is_go_outside_package(first, &t.file, ctx, go).then_some(None),
        },
    };
    let nodes = go_package_types(ctx, name, &dir);
    (!nodes.is_empty()).then(|| Some((GoTypeRef { name: name.to_string(), dir }, nodes)))
}
