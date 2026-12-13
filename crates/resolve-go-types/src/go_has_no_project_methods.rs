//! `go_has_no_project_methods`: whether a named Go type has none of the project's methods.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use resolve_go_packages::go_import_package_dir;
use resolve_go_memo::GoMemo;
use crate::go_written_type::go_written_type;
use crate::is_go_outside_type::is_go_outside_type;

/// Whether a Go named type a declaration in `r`'s file writes has none of the project's methods: a type from outside
/// the project (`http.ResponseWriter`), a predeclared one, or an alias of such a type (`type Ctx = context.Context`).
/// Not one written through a qualifier none of the file's imports names, or an unmapped internal package, which
/// can't be told (fork `goHasNoProjectMethods`, `src/resolution/name-matcher.ts:3250-3262`).
pub fn go_has_no_project_methods(named: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext, go: &GoMemo) -> bool {
    if is_go_outside_type(Some(named), &r.file_path, ctx, go) {
        return true;
    }
    if let Some((qualifier, _)) = named.split_once('.') {
        if go_import_package_dir(ctx, &go.packages, qualifier, &r.file_path).flatten().is_none() {
            return false;
        }
    }
    go_written_type(named, r, ctx, go) == Some(None)
}
