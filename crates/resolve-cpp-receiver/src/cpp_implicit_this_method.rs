//! `cpp_implicit_this_method`: the method a C++ call with no receiver, or on `this`, reaches from its caller.

use resolve_cpp_templates::CppBaseMemo;
use resolve_cpp_templates::is_cpp_class;
use resolve_cpp_overloads::cpp_code_lines;
use resolve_cpp_overloads::cpp_declarator_type;
use crate::cpp_enclosing_classes::cpp_enclosing_classes;
use crate::cpp_member_owner::cpp_member_owner;
use crate::cpp_method_of::cpp_method_of;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Whether a parameter or local of `caller` declares `name` on a line from the caller's first line to the call's,
/// its comments removed: a line where `cpp_declarator_type` reads a type for it (fork `isCppLocalName`,
/// name-matcher.ts:19815-19836, reduced to its declarator check). False for a class caller or one in another file.
fn is_local_name(name: &str, caller: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if caller.file_path != r.file_path || is_cpp_class(caller) {
        return false;
    }
    let Some(lines) = cpp_code_lines(&r.file_path, ctx) else {
        return false;
    };
    let first = (caller.start_line as usize).saturating_sub(1);
    lines
        .iter()
        .take(r.line as usize)
        .skip(first)
        .any(|line| line.contains(name) && cpp_declarator_type(line, name).is_some())
}

/// The method a C++ call of `name` reaches from `caller` when written with no receiver (`receiver` `"bare"`) or on
/// `this` (`"this"`) (fork `cppImplicitThisMethod`, name-matcher.ts:18756-18765, and `matchCppImplicitThisCall`'s
/// local check, :18732-18745): for each class C++ lookup passes through from the caller's class, innermost first,
/// that class's method or its nearest base's (`cpp_method_of`, standing in for `cppScopeMethod`, :19114-19155); the
/// first found wins, and a `this` call looks in the innermost class alone. None when the caller is no member of a
/// class, nothing is found, or a bare call names a parameter or local of the caller declared above it (unless it
/// names the caller itself, a recursion). The gtest `TEST_F` fixture owner, dependent-base skipping, member macros,
/// the inline-member preference and per-scope narrowing are not ported.
pub(crate) fn cpp_implicit_this_method(
    name: &str,
    receiver: &str,
    caller: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    bases: &CppBaseMemo,
) -> Option<Node> {
    let owner = cpp_member_owner(caller, ctx)?;
    let mut found = None;
    for scope in cpp_enclosing_classes(&owner, ctx) {
        found = cpp_method_of(&scope, name, r, ctx, bases);
        if found.is_some() || receiver == "this" {
            break;
        }
    }
    let found = found?;
    let shadowed = receiver == "bare" && name != caller.name && is_local_name(name, caller, r, ctx);
    (!shadowed).then_some(found)
}
