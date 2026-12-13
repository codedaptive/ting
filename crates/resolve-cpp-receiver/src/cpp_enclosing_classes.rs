//! `cpp_enclosing_classes`: the classes C++ name lookup passes through from a member of a class.

use resolve_cpp_syntax::cpp_parent_scope;
use resolve_cpp_templates::is_cpp_class;
use resolve_base_model::context::ResolutionContext;

/// How many class scopes the lookup passes through at most (fork `cppClassScopesAround`'s `hops < 8`,
/// name-matcher.ts:19073).
const MAX_SCOPES: usize = 8;

/// The classes C++ name lookup passes through from a member of the class `owner`, innermost first: `owner`, then each
/// scope it is nested in (cut at the last `::`) while that is a class, stopping at the first that is not (a
/// namespace), at most `MAX_SCOPES` (fork `cppEnclosingClasses` and `cppClassScopesAround`, name-matcher.ts:19060-19094).
/// The fork's hop from a local class to its function's class and its per-scope declaration narrowing are not ported.
pub(crate) fn cpp_enclosing_classes(owner: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut scopes = vec![owner.to_owned()];
    let mut scope = cpp_parent_scope(owner);
    while scopes.len() < MAX_SCOPES
        && !scope.is_empty()
        && ctx.get_nodes_by_qualified_name(scope).iter().any(is_cpp_class)
    {
        scopes.push(scope.to_owned());
        scope = cpp_parent_scope(scope);
    }
    scopes
}
