//! `local_declaration_scope`: the function body a variable declaration is local to.

use resolve_lua::is_lua_local;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// The lines (first, last) of the innermost multi-line function or method of the candidate's file that holds its
/// first line, when the declaration is local to it (fork `localDeclarationScope`); `None` for a declaration at file,
/// class or object level. A function starting on the same line at or after the candidate's column does not hold it.
/// C and C++ nesting is an extraction artifact, never a scope. A Lua or Luau declaration that is not `local`
/// (`is_lua_local`) has none: a global assigned inside a function is still global (fork :1835). The fork's Scala-block
/// rule is not ported.
pub(crate) fn local_declaration_scope(
    candidate: &Node,
    ctx: &dyn ResolutionContext,
) -> Option<(u32, u32)> {
    if matches!(candidate.language, Language::C | Language::Cpp)
        || (matches!(candidate.language, Language::Lua | Language::Luau) && !is_lua_local(candidate, ctx))
    {
        return None;
    }
    let mut scope: Option<(u32, u32)> = None;
    for n in ctx.shared_nodes_in_file(&candidate.file_path).iter() {
        if !matches!(n.kind, NodeKind::Function | NodeKind::Method) || n.id == candidate.id {
            continue;
        }
        if n.start_line > candidate.start_line
            || n.end_line < candidate.start_line
            || n.start_line == n.end_line
        {
            continue;
        }
        if n.start_line == candidate.start_line && n.start_column >= candidate.start_column {
            continue;
        }
        if scope.is_none_or(|(s, e)| n.end_line - n.start_line < e - s) {
            scope = Some((n.start_line, n.end_line));
        }
    }
    scope
}
