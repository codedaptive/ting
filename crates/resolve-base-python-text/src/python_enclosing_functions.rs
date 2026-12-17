//! The functions and methods around a Python reference, innermost first.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::{Node, NodeKind};

/// The function and method nodes of `r`'s file whose lines hold `r.line` (`start_line <= r.line <= end_line`),
/// sorted by start line, the latest first, so the innermost comes first (fork name-matcher.ts:699-701 in
/// `pythonBindsLocally` and :727-729 in `pythonFunctionModuleAlias`, the same filter and sort). The sort is stable,
/// as JavaScript's is: nodes starting on one line keep the file's order.
pub fn python_enclosing_functions(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let mut scopes: Vec<Node> = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|n| {
            matches!(n.kind, NodeKind::Function | NodeKind::Method) && n.start_line <= r.line && n.end_line >= r.line
        })
        .collect();
    scopes.sort_by(|a, b| b.start_line.cmp(&a.start_line));
    scopes
}
