//! `go_written_type`: the project type a Go type written at a reference names.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use resolve_go_packages::{go_import_package_dir, go_package_types};
use resolve_go_memo::GoMemo;
use crate::go_alias_target::go_alias_target;
use crate::is_go_builtin_field_type::is_go_builtin_field_type;
use resolve_go_memo::GoTypeRef;

/// `KVServer`, `*pipe`, `storage.Store`, `*List[int]`: anything else is a type literal.
static NAMED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\*?\s*(?:([A-Za-z_][A-Za-z0-9_]*)\s*\.\s*)?([A-Za-z_][A-Za-z0-9_]*)\s*(?:\[[\s\S]*\])?$").ok()
});

/// The project type a Go type written in `r`'s file names (`KVServer`, `*pipe`, `storage.Store`, `*List[int]`), with
/// the directory of the package that declares it, found where Go finds it: in the file's own package or a package it
/// dot-imports for a bare name, in the imported package for a qualified one (fork `goWrittenType`,
/// `src/resolution/name-matcher.ts:26070-26104`). `Some(None)` for a type found in none: one from outside the
/// project (`http.Flusher`, or a bare name only a dot-imported outside package can give), a predeclared one
/// (`error`) or an alias of such a type, none of which has a method the project declares. `None` for one it can't
/// tell: a type literal (`interface{ Flush() }`), a name no package of the project declares (a type declared inside
/// a function, a type parameter), a type the imported project package doesn't hold.
pub fn go_written_type(
    written: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<GoTypeRef>> {
    let m = NAMED.as_ref()?.captures(written)?;
    let name = &m[2];
    let declares = |dir: &str| !go_package_types(ctx, name, dir).is_empty();
    let dir = match m.get(1) {
        Some(qualifier) => {
            let Some(dir) = go_import_package_dir(ctx, &go.packages, qualifier.as_str(), &r.file_path).flatten()
            else {
                return Some(None);
            };
            if !declares(&dir) {
                return None;
            }
            dir
        }
        None => {
            let Some(dir) = go.packages.bare_type_dir(ctx, name, &r.file_path) else { return Some(None) };
            if !declares(&dir) {
                return is_go_builtin_field_type(name).then_some(None);
            }
            dir
        }
    };
    // An alias of a type from outside the project (`type Ctx = context.Context`) has that type's methods, none the
    // project declares.
    if go_package_types(ctx, name, &dir).iter().all(|t| go_alias_target(t, ctx, go) == Some(None)) {
        return Some(None);
    }
    Some(Some(GoTypeRef { name: name.to_string(), dir }))
}
