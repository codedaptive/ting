//! `cpp_type_named`: the C or C++ type declaration a written name names, looked up from given scopes.

use crate::cpp_declared::CppDeclared;
use crate::cpp_declared_named::cpp_declared_named;
use crate::cpp_lookup::CppLookup;
use resolve_cpp_syntax::cpp_type_segments;
use crate::lookup_segments::lookup_segments;
use shared_model::Node;

/// The declaration `written` names, looked up from `scopes` (innermost first) by `lookup_segments`, for code at
/// `lookup`'s site (fork `classNode` of `cppTypeNamed` with `site.declared`, cpp-supertypes.ts:374-415,
/// cpp-type-aliases.ts:705-720). None: no scope declares it, and lookup goes on. `Some(None)`: it names no
/// particular type (the scope steps stop there with no edge; a `using` step counts it a miss): `written` is not a
/// plain type name, it names a namespace or other kind, or it has an alias in the middle (`Alias::Inner`, whose
/// aliased type the fork follows and this port does not). Else the declaration `cpp_declared_named` chooses: the
/// class, the enum or the alias the name ends on, or for an alias the definition of its name in a file that includes
/// the alias's, when there is one.
pub fn cpp_type_named(
    written: &str,
    scopes: &[String],
    lookup: &CppLookup,
) -> Option<Option<Node>> {
    let Some((names, _)) = cpp_type_segments(written) else {
        return Some(None);
    };
    let (found, next) = lookup_segments(&names, scopes, lookup);
    let qualified = match found? {
        CppDeclared::Class(qualified) | CppDeclared::Enum(qualified) => qualified,
        CppDeclared::Alias(qualified) if next == names.len() => qualified,
        CppDeclared::Alias(_) | CppDeclared::Other => return Some(None),
    };
    cpp_declared_named(&qualified, lookup)
}
