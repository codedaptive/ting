//! The lines of a Python file that belong to one scope itself.

use resolve_base_model::context::ResolutionContext;
use ::shared_model::{Node, NodeKind};

use super::python_member_lines;

/// The 0-based line indexes, in order, that belong to `scope` itself (`None`: the module), not to a function,
/// method or class nested in it (fork `pythonOwnLines`, name-matcher.ts:592-605). The scope runs from its start
/// line to its end line, cut at the file's last line. A nested node counts only when it lies wholly inside the
/// scope and starts after the scope's own first line; its lines, start to end, are left out. A scope that starts
/// past the file's end owns nothing.
pub fn python_own_lines(
    scope: Option<&Node>,
    file_path: &str,
    ctx: &dyn ResolutionContext,
) -> Vec<usize> {
    let count = python_member_lines(file_path, ctx).len();
    let from = scope.map_or(1, |s| s.start_line as usize);
    let to = scope.map_or(count, |s| (s.end_line as usize).min(count));
    if to < from {
        return Vec::new();
    }
    let mut nested = vec![false; to - from + 1];
    for n in ctx.get_nodes_in_file(file_path) {
        if !matches!(
            n.kind,
            NodeKind::Function | NodeKind::Method | NodeKind::Class
        ) || scope.is_some_and(|s| s.id == n.id || n.start_line <= s.start_line)
        {
            continue;
        }
        let (start, end) = (n.start_line as usize, n.end_line as usize);
        if start < from || end > to || end < start {
            continue;
        }
        nested[start - from..=end - from].fill(true);
    }
    (from..=to)
        .filter(|l| !nested[l - from])
        .filter_map(|l| l.checked_sub(1))
        .collect()
}
