//! `cpp_return_class`: the C++ class a method or function returns.

use resolve_cpp_using::CppDeclaredMemos;
use resolve_cpp_templates::is_cpp_class;
use crate::cpp_class_written::cpp_class_written;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// The one class, struct or union the project declares as `name`, when every such node shares one qualified name.
fn sole_class_named(name: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let mut classes = ctx.get_nodes_by_name(name).into_iter().filter(is_cpp_class);
    let first = classes.next()?;
    classes.all(|n| n.qualified_name == first.qualified_name).then_some(first)
}

/// The class `method` returns, for the reference `r` (fork `lookupCalleeReturnType`, name-matcher.ts:20451-20485, and
/// `resolveCppCallResultType`, as `matchCppCallChain` uses them, :20842-20853). The stored return type (its last
/// segment, e.g. `Argument`) is looked up by `cpp_class_written` from the method's own scope, as C++ looks up a
/// member function's return type: `Argument` in `argparse::ArgumentParser::add_argument` names `argparse::Argument`.
/// When that finds no class, the one class of that name the project declares under a single qualified name (the
/// fork's `resolveMethodOnType` by the type's name). None when the method records no return type, or no such class
/// is decided.
pub(crate) fn cpp_return_class(
    method: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memos: &CppDeclaredMemos,
) -> Option<Node> {
    let returned = method.return_type.as_deref().filter(|t| !t.is_empty())?;
    cpp_class_written(returned, method, &method.qualified_name, r, ctx, memos)
        .or_else(|| sole_class_named(returned, ctx))
}
