//! `match_go_stdlib_named_local_call`: a Go call through a parameter or local named like a standard-library package.

use resolve_standard_methods::go_std_method_name;
use resolve_go_types::go_method_on_type;
use resolve_go_memo::GoLocalValue;
use resolve_go_packages::go_package_dir;
use resolve_go_memo::GoMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_files::is_test_path;
use shared_model::{Language, NodeKind};

/// The Go call `receiver.method` through a parameter or local named like a standard-library package
/// (`is_go_stdlib_package`), resolved by what its declaration says it holds (`value`, from `go_local_value_of`), never by
/// its name: `plugin`, `printer`, `path` and `user` fit many of a big tree's types (fork
/// `matchGoStdlibNamedLocalCall`, `src/resolution/name-matcher.ts:26235-26253`).
/// - A project type calls its own method, one an interface or an embedding gives it, or nothing (`go_method_on_type`,
///   0.9).
/// - A value a project package hands out calls a method of that package: the one of the type named like the
///   variable (`printer::Print` for `printer`), else the only one of the name there (0.8); none when several are.
/// - Any other value, or one whose package declares no method of the name, calls the one method of the name the
///   project declares, unless that name is a standard one (`go_std_method_name`) (0.7).
///
/// Only Go methods count, never the calling node, and a test file's method only from a test file (`is_test_path`).
pub(crate) fn match_go_stdlib_named_local_call(
    receiver: &str,
    method: &str,
    value: &GoLocalValue,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    let by = ResolvedBy::InstanceMethod;
    let origin = match value {
        GoLocalValue::Type(t) => return go_method_on_type(&t.name, method, r, ctx, go, Some(&t.dir), 0.9, by, 0),
        GoLocalValue::Origin(origin) => origin,
    };
    let test_caller = is_test_path(&r.file_path);
    let methods: Vec<_> = ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|n| {
            n.kind == NodeKind::Method
                && n.language == Language::Go
                && n.id != r.from_node_id
                && (test_caller || !is_test_path(&n.file_path))
        })
        .collect();
    let own: Vec<_> = methods
        .iter()
        .filter(|n| origin.as_deref().is_some_and(|dir| go_package_dir(&n.file_path) == dir))
        .collect();
    if !own.is_empty() {
        let qualified = format!("{receiver}::{method}");
        let named: Vec<_> = own.iter().copied().filter(|n| n.qualified_name == qualified).collect();
        let pool = if named.is_empty() { own } else { named };
        return match pool.as_slice() {
            [only] => Some(ResolvedRef::new(r, &only.id, 0.8, by)),
            _ => None,
        };
    }
    match methods.as_slice() {
        [only] if !go_std_method_name(method) => Some(ResolvedRef::new(r, &only.id, 0.7, by)),
        _ => None,
    }
}
