//! `lua_local_decl`: the `local name = …` a Lua line sees.

use crate::is_lua_local::is_lua_local;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// The `local name = …` in scope at `line` of `file` (fork `luaLocalDecl`, name-matcher.ts:2535-2562): the nearest
/// `local` variable node above it, with a signature, that no function holds unless that function also holds `line`.
/// A function's own locals are not nodes (kong's `local clear_header = kong.response.clear_header` in an access
/// handler), so when no such node lies inside the innermost function around `line`, that function's lines above
/// `line` are read for one, nearest first. One found that way comes back as the file node renamed: a variable named
/// `name` on that line, its signature `= <right-hand side>`, as the fork spreads the file node; a file with no file
/// node gives the node found before, if any.
pub(crate) fn lua_local_decl(name: &str, file: &str, line: u32, ctx: &dyn ResolutionContext) -> Option<Node> {
    let nodes = ctx.shared_nodes_in_file(file);
    let fns: Vec<&Node> = nodes.iter().filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method)).collect();
    let holds = |f: &Node, at: u32| f.start_line <= at && at <= f.end_line;
    let mut best: Option<&Node> = None;
    for n in nodes.iter() {
        if n.name != name || n.kind != NodeKind::Variable || n.start_line > line || n.signature.is_none() {
            continue;
        }
        if fns.iter().any(|f| holds(f, n.start_line) && !holds(f, line)) || !is_lua_local(n, ctx) {
            continue;
        }
        if best.is_none_or(|b| n.start_line > b.start_line) {
            best = Some(n);
        }
    }
    let inner = fns.iter().filter(|f| holds(f, line) && f.start_line < line).min_by_key(|f| f.end_line - f.start_line);
    inner
        .filter(|f| best.is_none_or(|b| b.start_line < f.start_line))
        .and_then(|f| function_local(name, file, line, f.start_line, &nodes, ctx))
        .or_else(|| best.cloned())
}

/// The nearest `local name = <rhs>` line strictly between `start` and `line`, as the renamed file node.
fn function_local(name: &str, file: &str, line: u32, start: u32, nodes: &[Node], ctx: &dyn ResolutionContext) -> Option<Node> {
    let lines = file_lines(ctx, file);
    let text = |at: u32| {
        let index = usize::try_from(at).ok()?.checked_sub(1)?;
        lines.as_deref()?.get(index).map(String::as_str)
    };
    let (at, rhs) = (start + 1..line).rev().find_map(|at| local_rhs(text(at).unwrap_or(""), name).map(|rhs| (at, rhs)))?;
    let file_node = nodes.iter().find(|n| n.kind == NodeKind::File)?;
    Some(Node {
        name: name.to_string(),
        kind: NodeKind::Variable,
        signature: Some(format!("= {rhs}")),
        start_line: at,
        end_line: at,
        ..file_node.clone()
    })
}

/// The right-hand side of `text` when it is `local <name> = <rhs>` (`^\s*local\s+NAME\s*=\s*(.+?)\s*$`), trimmed.
fn local_rhs<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let after_local = text.trim_start().strip_prefix("local")?;
    if !after_local.starts_with(char::is_whitespace) {
        return None;
    }
    let after_eq = after_local.trim_start().strip_prefix(name)?.trim_start().strip_prefix('=')?;
    (!after_eq.is_empty()).then(|| after_eq.trim())
}
