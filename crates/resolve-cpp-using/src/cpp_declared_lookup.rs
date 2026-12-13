//! `cpp_declared_lookup`: what one C or C++ type name written in a holder names, by C++ name lookup.

use crate::cpp_declared_memos::CppDeclaredMemos;
use crate::cpp_declared_name_refused::cpp_declared_name_refused;
use resolve_cpp_lookup::CppLookup;
use resolve_cpp_syntax::cpp_scopes_within;
use resolve_cpp_lookup::cpp_type_named;
use resolve_cpp_syntax::cpp_type_segments;
use crate::cpp_using_lookup::cpp_using_lookup;
use crate::sole_c_tail::sole_c_tail;
use shared_model::Node;

/// The type `written` names from `scope` in `holder`, for code at `lookup`'s site (fork `cppClassWritten` and the
/// declared path of `lookUpCppClass`, cpp-supertypes.ts:250-334). None: nothing the file can see is named so.
/// `Some(None)`: no edge, the lookup stops. Else the type, and whether C++ name lookup found it (`true`) or it is the
/// sole C type of that tail (`false`).
///
/// A name refused before lookup (`cpp_declared_name_refused`: not a plain type name, a template parameter in scope at
/// the holder) stops. Else it is looked up from `scope` and each scope around it short of the global one, a
/// `::`-global name from the global scope alone, a class scope with its bases, a qualified name by its longest spelled
/// prefix and then a segment at a time (`cpp_type_named`); then through the `using`s and namespace aliases written
/// before it, and the global scope (`cpp_using_lookup`); then, in C only, as the sole visible type whose qualified name
/// equals or ends with the name's segments joined by `::`.
pub fn cpp_declared_lookup(
    written: &str,
    holder: &Node,
    scope: &str,
    memos: &CppDeclaredMemos,
    lookup: &CppLookup,
) -> Option<Option<(Node, bool)>> {
    if cpp_declared_name_refused(written, holder, lookup.ctx, memos.templates) {
        return Some(None);
    }
    let Some((segments, _)) = cpp_type_segments(written) else {
        return Some(None);
    };
    let exact = |found: Option<Node>| Some(found.map(|node| (node, true)));
    let scopes = cpp_scopes_within(scope);
    let global = written.starts_with("::");
    let global_scope = [String::new()];
    let lexical = if global { &global_scope[..] } else { &scopes[..scopes.len() - 1] };
    if let Some(found) = cpp_type_named(written, lexical, lookup) {
        return exact(found);
    }
    if let Some(found) = cpp_using_lookup(written, &segments, global, &scopes, memos.usings, lookup) {
        return exact(found);
    }
    sole_c_tail(&segments, holder, lookup.ctx, lookup.visible).map(|node| Some((node, false)))
}
