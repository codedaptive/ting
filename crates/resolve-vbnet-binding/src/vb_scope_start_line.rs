//! `vb_scope_start_line`: the line a VB.NET reference's own declarations start on.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// The 0-based line a reference's own declarations start on (fork `scopeStartLine`, vbnet-receivers.ts:336-349): the
/// first line of the method, function, property or field it is in when that node is in the reference's file and spans
/// its line; else the latest-starting method, function or property of the file that spans the line; else the line
/// above the reference's own (its 0-based line), so a binding is looked for on that line alone.
pub(crate) fn vb_scope_start_line(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> usize {
    let spans = |start: u32, end: u32| start <= r.line && end >= r.line;
    let from = ctx.get_node_by_id(&r.from_node_id).filter(|from| {
        from.file_path == r.file_path
            && spans(from.start_line, from.end_line)
            && matches!(from.kind, NodeKind::Method | NodeKind::Function | NodeKind::Property | NodeKind::Field)
    });
    if let Some(from) = from {
        return from.start_line.saturating_sub(1) as usize;
    }
    ctx.get_nodes_in_file(&r.file_path)
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Function | NodeKind::Property))
        .filter(|n| n.start_line >= 1 && spans(n.start_line, n.end_line))
        .map(|n| n.start_line as usize - 1)
        .max()
        .unwrap_or_else(|| r.line.saturating_sub(1) as usize)
}
