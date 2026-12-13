//! `cpp_typed_receiver_method`: the method a C++ call on a one-name receiver reaches through its declared type.

use std::sync::LazyLock;

use resolve_cpp_using::CppDeclaredMemos;
use resolve_cpp_templates::is_cpp_class;
use crate::cpp_class_written::cpp_class_written;
use crate::cpp_implicit_this_method::cpp_implicit_this_method;
use crate::cpp_lacks_method::cpp_lacks_method;
use crate::cpp_member_operator::cpp_member_operator;
use crate::cpp_method_of::cpp_method_of;
use crate::cpp_receiver_decl::CppReceiverDecl;
use crate::cpp_receiver_declaration::cpp_receiver_declaration;
use crate::cpp_return_class::cpp_return_class;
use crate::is_cpp_library_type::is_cpp_library_type;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use regex::Regex;

/// How deep receivers typed through other receivers' calls are followed (fork `resolveCppCallResultType`'s
/// `depth > 3`, name-matcher.ts:20512).
const MAX_DEPTH: usize = 3;

/// `std::make_unique<T>(…)` or `make_shared<T>(…)`: the smart pointer to `T` it makes, `T` qualified or not (fork
/// `resolveCppCallResultType`, name-matcher.ts:20515, reads one name).
static MAKE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(?:(?:::)?std\s*::\s*)?make_(?:unique|shared)\s*<\s*((?:::)?[A-Za-z_][A-Za-z0-9_]*(?:\s*::\s*[A-Za-z_][A-Za-z0-9_]*)*)\s*>").ok()
});
/// A call on another one-name receiver: `recv.f(…)` or `recv->f(…)`.
static MEMBER_CALL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^([A-Za-z_][A-Za-z0-9_]*)\s*(?:\.|->)\s*([A-Za-z_][A-Za-z0-9_]*)\s*\(").ok()
});
/// A bare call `f(…)` or a construction `Type(…)`, `Type{…}`, `ns::Type(…)`.
static NAME_CALL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^((?:::)?[A-Za-z_][A-Za-z0-9_]*(?:\s*::\s*[A-Za-z_][A-Za-z0-9_]*)*)\s*[({]").ok()
});

mod initializer;
use initializer::{initializer_class};

/// The method by the declared type's last name (fork `resolveMethodOnType` at 0.9 'instance-method',
/// name-matcher.ts:24834-24842): the classes of that name each give theirs by `cpp_method_of`; one target qualified
/// name among them decides. With no class of that name, a capitalized one is an outside type, whose method is no
/// project method (fork `isUndeclaredTypeName`, :24896).
fn method_by_type_name(
    written: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memos: &CppDeclaredMemos,
) -> Option<Option<Node>> {
    let last = written.rsplit("::").next().unwrap_or(written);
    let classes: Vec<Node> = ctx.get_nodes_by_name(last).into_iter().filter(is_cpp_class).collect();
    if classes.is_empty() {
        return last.starts_with(|c: char| c.is_ascii_uppercase()).then_some(None);
    }
    let mut targets = classes
        .iter()
        .filter_map(|cls| cpp_method_of(&cls.qualified_name, method, r, ctx, memos.bases));
    let first = targets.next()?;
    targets.all(|t| t.qualified_name == first.qualified_name).then_some(Some(first))
}

/// The method a receiver the calling function or its class declares reaches through the class C++ lookup finds for
/// its type from where it is declared (fork `matchCppDeclaredTypeCall`, name-matcher.ts:18462-18490). Undecided (outer
/// None) when the call's operator is not the one its declaration takes (`->` through a `*`, else `.`), lookup finds
/// no class, or the class lacks the method without `cpp_lacks_method` holding; `Some(None)` for a standard-library
/// type or a class that surely lacks it.
fn declared_type_method(
    receiver: &str,
    method: &str,
    decl: &CppReceiverDecl,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memos: &CppDeclaredMemos,
) -> Option<Option<Node>> {
    let operator = if decl.pointer { "->" } else { "." };
    if cpp_member_operator(receiver, r, ctx) != Some(operator) {
        return None;
    }
    if is_cpp_library_type(&decl.written) {
        return Some(None);
    }
    let holder = ctx.get_node_by_id(&decl.holder_id)?;
    let class = cpp_class_written(&decl.written, &holder, &decl.scope, r, ctx, memos)?;
    match cpp_method_of(&class.qualified_name, method, r, ctx, memos.bases) {
        Some(found) => Some(Some(found)),
        None => cpp_lacks_method(&class, ctx, memos).then_some(None),
    }
}

/// The method the C++ call `receiver.method` or `receiver->method` reaches through the receiver's declared type (fork
/// `matchMethodCall`'s C++ branch, name-matcher.ts:24585-24630, then its `resolveMethodOnType` step, :24834-24896).
/// Outer None: undecided, the ordinary strategies go on; `Some(None)`: no project method; `Some(Some(node))`: the
/// method.
/// - An `auto` receiver has its initializer's class (`initializer_class`), whose method decides; else undecided.
/// - A receiver the calling function or its class declares is decided by `declared_type_method` when that decides.
/// - Otherwise the method is found by the type's last name (`method_by_type_name`).
///
/// Undecided past `MAX_DEPTH` receivers deep, when nothing declares the receiver, or when an `auto` receiver's class
/// lacks the method. The fork's aliases, an `auto` initializer `new T(…)`, outside qualified types, `->` through an
/// outside type and namesake narrowing are not ported.
pub(crate) fn cpp_typed_receiver_method(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memos: &CppDeclaredMemos,
    depth: usize,
) -> Option<Option<Node>> {
    if depth > MAX_DEPTH {
        return None;
    }
    let decl = cpp_receiver_declaration(receiver, r, ctx, memos.bases)?;
    if decl.written == "auto" {
        let class = initializer_class(receiver, &decl, r, ctx, memos, depth)?;
        return cpp_method_of(&class.qualified_name, method, r, ctx, memos.bases).map(Some);
    }
    if let Some(decided) = decl.callers.then(|| declared_type_method(receiver, method, &decl, r, ctx, memos)).flatten() {
        return Some(decided);
    }
    method_by_type_name(&decl.written, method, r, ctx, memos)
}
