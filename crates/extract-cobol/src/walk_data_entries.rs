//! cobol.ts:171-252 `walkDataEntries`: DATA DIVISION entries nested by level number.

use super::{
    collapse, current_scope, end_line_of, group_end, handle_copy, handle_exec, is_top_level, read_data_items,
};
use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

/// Walks a working-storage section's children or a record description list. An entry closes every open item at
/// its level or deeper (a 01, 66 or 77 closes all); a named item becomes a `variable` at top level or a `field`
/// inside the open item, spans its group (`group_end`) and opens a scope. An 88-level condition becomes a
/// `constant` of its own lines in the open item and opens nothing. FILLER and unnamed entries are skipped after
/// closing. COPY and EXEC entries are handled in place; every scope opened here is closed on return.
pub(crate) fn walk_data_entries(entries: &[Node], ctx: &mut ExtractorContext) {
    let source = ctx.walk_source();
    let items = read_data_items(entries, source);
    let mut open: Vec<i64> = Vec::new();
    for (i, &entry) in entries.iter().enumerate() {
        match entry.kind() {
            "copy_statement" => handle_copy(entry, ctx),
            "exec_statement" => {
                let from = current_scope(ctx);
                handle_exec(entry, ctx, &from);
            }
            _ => {}
        }
        let Some(item) = items[i] else {
            continue;
        };
        let is_condition = item.level == 88;
        if !is_condition {
            close_to(&mut open, if is_top_level(item.level) { 0 } else { item.level }, ctx);
        }
        let Some(name) = item.name.filter(|name| !name.is_empty() && !name.eq_ignore_ascii_case("FILLER")) else {
            continue;
        };
        let (kind, end) = match (is_condition, open.is_empty()) {
            (true, _) => (NodeKind::Constant, end_line_of(item.node, &source)),
            (false, true) => (NodeKind::Variable, group_end(item, &items[i + 1..], &source)),
            (false, false) => (NodeKind::Field, group_end(item, &items[i + 1..], &source)),
        };
        let extra = NodeExtra {
            signature: Some(collapse(source.node_text(item.node))),
            ..NodeExtra::default()
        };
        let Some(index) = ctx.create_node(kind, name, item.node, extra) else {
            continue;
        };
        ctx.result.nodes[index].end_line = end;
        if !is_condition {
            ctx.push_scope(ctx.result.nodes[index].id.clone());
            open.push(item.level);
        }
    }
    for _ in open {
        ctx.pop_scope();
    }
}

/// Closes the open items whose level is `level` or deeper, innermost first.
fn close_to(open: &mut Vec<i64>, level: i64, ctx: &mut ExtractorContext) {
    while open.last().is_some_and(|&last| last >= level) {
        open.pop();
        ctx.pop_scope();
    }
}
