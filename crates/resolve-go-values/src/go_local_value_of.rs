//! `go_local_value_of`: what a Go parameter or local holds where a reference reads it.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use resolve_go_declarations::GoDecl;
use resolve_go_types::go_written_type;
use resolve_go_packages::{go_import_package_dir, go_package_dir};
use resolve_go_memo::GoMemo;
use crate::go_asserted_local_type::go_asserted_local_type;
use resolve_go_memo::GoLocalValue;

/// What the Go parameter or local `name`, declared by `local`, holds where `r` reads it (fork `goLocalValue`,
/// `src/resolution/name-matcher.ts:26192-26199`): the project type it is written or asserted as (`func(context
/// *Context)`, `parser := &files{…}`); else, for a value a function of the file's own package hands out (`context :=
/// NewSecurityContext(…)`), the file's package directory; else the directory of the project package a `pkg.Name(…)`
/// value comes from (`trace := traceutil.Get(ctx)`), `Origin(None)` when no call says so. `None` for a value with no
/// method the project declares: a type from outside the project or a predeclared one, or what an outside package's
/// function hands out (`scanner := bufio.NewScanner(f)`).
pub fn go_local_value_of(
    name: &str,
    local: &GoDecl,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<GoLocalValue> {
    let written = go_asserted_local_type(name, r, ctx, go).or_else(|| local.type_.clone());
    if let Some(typed) = written.and_then(|w| go_written_type(&w, r, ctx, go)) {
        return typed.map(GoLocalValue::Type);
    }
    if local.callee.is_some() {
        return Some(GoLocalValue::Origin(Some(go_package_dir(&r.file_path))));
    }
    match local.from.as_deref().and_then(|from| go_import_package_dir(ctx, &go.packages, from, &r.file_path)) {
        Some(None) => None,
        Some(dir) => Some(GoLocalValue::Origin(dir)),
        None => Some(GoLocalValue::Origin(None)),
    }
}
