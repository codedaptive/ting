//! `go_receiver`: the Go receiver step of a reference's name match.

use resolve_qualified::match_class_method;
use resolve_standard_methods::{go_typed_receiver_call, match_go_package_value_call, match_go_stdlib_named_local_call};
use resolve_method_guesses::receiver_name_guesses;
use resolve_receiver_words::split_method_ref;
use resolve_go_memo::is_go_stdlib_package;
use resolve_go_values::go_local_value_of;
use resolve_go_qualifiers::go_ref_local_decl;
use resolve_go_memo::GoMemo;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};

/// The Go receiver step. The driver drops a call through a standard-library package name before this step
/// (`is_go_stdlib_dropped_call`), and `match_reference` decides a call whose receiver has a `.` of its own
/// (`decide_go_chain_call`), so a dotted call here has a plain receiver. For a dotted call: a parameter or local named
/// like a standard-library package decides by what its declaration says it holds (`go_stdlib_named_local`, fork
/// name-matcher.ts:24510-24515), else a package-level variable or constant's declared type decides
/// (`match_go_package_value_call`, :24518-24522), else the receiver's declaration in scope (`go_typed_receiver_call`,
/// :24577-24900), each a no-target included; a call they leave open takes `match_class_method`, then the
/// receiver-name guesses (the fork's strategies 2 and 3, :25242, :25314, which it runs for a receiver whose type the
/// typed step leaves open: `cn.walk` on an untyped `cn` guesses `node::walk`). A name that is no dotted call takes
/// `match_class_method` alone.
pub(crate) fn go_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    go: &GoMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let simple = split_method_ref(&r.reference_name).filter(|(_, _, dotted)| *dotted);
    let Some((receiver, method, _)) = simple else {
        return match_class_method(r, ctx);
    };
    go_stdlib_named_local(receiver, method, r, ctx, go)
        .or_else(|| match_go_package_value_call(receiver, method, r, ctx, go))
        .or_else(|| go_typed_receiver_call(receiver, method, r, ctx, go))
        .unwrap_or_else(|| {
            match_class_method(r, ctx).or_else(|| receiver_name_guesses(receiver, method, true, r, ctx, exact, imports))
        })
}

/// The decided answer for a Go call through a parameter or local named like a standard-library package (fork
/// name-matcher.ts:24510-24515): none for a value with no project method (`go_local_value_of`'s `None`), else
/// `match_go_stdlib_named_local_call`'s. `None`, leaving the call open, when the receiver is no such name or no
/// parameter or local declares it where the call is.
fn go_stdlib_named_local(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<ResolvedRef>> {
    if !is_go_stdlib_package(receiver) {
        return None;
    }
    let local = go_ref_local_decl(receiver, r, ctx, go)?;
    let value = go_local_value_of(receiver, &local, r, ctx, go);
    Some(value.and_then(|v| match_go_stdlib_named_local_call(receiver, method, &v, r, ctx, go)))
}
