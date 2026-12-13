//! `match_go_package_value_call`: a Go call through a variable or constant its package declares at the top level.

use resolve_go_syntax::go_named_type;
use resolve_go_types::{go_declared_type_package, go_method_on_type, go_unread_file_declares, is_go_builtin_field_type, is_go_outside_type};
use resolve_go_values::go_package_value_type_of;
use resolve_go_packages::{go_package_dir, go_package_types};
use resolve_go_qualifiers::go_ref_local_decl;
use resolve_go_memo::GoMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Language, Node, NodeKind};

/// The Go call `receiver.method` through a package-level `var` or `const` of the calling file's package, in this
/// file or another, read by that declaration as a local's is (fork `matchGoPackageValueCall`, name-matcher.ts:
/// 26270-26306): `Some(Some(edge))` for the method of the project type it is declared as, `Some(None)` for a type
/// from outside the project, a predeclared type, a type literal, a value an outside package hands out, or a type
/// whose method is declared in a file the index couldn't read. `None`, for the steps after it, when the name is no
/// such declaration where the call is (a local or parameter binds it, the file imports a package by it), when the
/// declarations of the package's files (its external tests' `package foo_test` aside) disagree or say no type, or when
/// no method of the project type it names is found.
pub(crate) fn match_go_package_value_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<ResolvedRef>> {
    let dir = go_package_dir(&r.file_path);
    let decls: Vec<Node> = ctx
        .get_nodes_by_name(receiver)
        .into_iter()
        .filter(|n| {
            n.language == Language::Go
                && matches!(n.kind, NodeKind::Variable | NodeKind::Constant)
                && go_package_dir(&n.file_path) == dir
        })
        .collect();
    if decls.is_empty()
        || go.packages.imports(ctx, &r.file_path).iter().any(|i| i.local_name == receiver)
        || go_ref_local_decl(receiver, r, ctx, go).is_some()
    {
        return None;
    }
    let Some((written, file)) = package_spec(&decls, r, ctx, go)? else { return Some(None) };
    let Some(named) = go_named_type(&written).filter(|n| !is_go_outside_type(Some(n), &file, ctx, go)) else {
        return Some(None);
    };
    let (qualified, name) = named.split_once('.').map_or((false, named.as_str()), |(_, name)| (true, name));
    if !qualified && is_go_builtin_field_type(name) {
        return Some(None);
    }
    let Some(pkg_dir) = go_declared_type_package(Some(&named), &file, ctx, go) else {
        return (!qualified).then_some(None);
    };
    if go_package_types(ctx, name, &pkg_dir).is_empty() {
        return None;
    }
    // A project type whose methods aren't found is left to the steps after it (kubernetes' `runtime.Codec`, defined
    // over an interface), unless it declares the method in a file the index couldn't read.
    match go_method_on_type(name, method, r, ctx, go, Some(&pkg_dir), 0.9, ResolvedBy::InstanceMethod, 0) {
        Some(found) => Some(Some(found)),
        None => go_unread_file_declares(name, method, &pkg_dir, ctx, go).then_some(None),
    }
}

/// The type, as (written type, declaring file), the declarations in files of the calling file's package clause agree
/// on (`go_package_value_type_of`, whose `Some(None)` is a value with no project method). `None` when there are none,
/// one says no type, or two differ: files for other build targets may declare it differently.
fn package_spec(
    decls: &[Node],
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<(String, String)>> {
    let pkg = go.package_clause(ctx, &r.file_path);
    let mut agreed = None;
    for d in decls.iter().filter(|d| go.package_clause(ctx, &d.file_path) == pkg) {
        let t = go_package_value_type_of(d, ctx, go)?.map(|t| (t.written, t.file));
        if agreed.as_ref().is_some_and(|seen| squash(seen) != squash(&t)) {
            return None;
        }
        agreed = Some(t);
    }
    agreed
}

/// A spec's written type with its whitespace dropped, as the fork compares them (`written.replace(/\s/g, '')`).
fn squash(t: &Option<(String, String)>) -> Option<String> {
    t.as_ref().map(|(written, _)| written.chars().filter(|c| !c.is_whitespace()).collect())
}
