use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;
use super::DataItem;

/// The top of the scope stack; the walk opens it with the file node, so it is empty only on an empty stack.
pub(crate) fn current_scope(ctx: &ExtractorContext) -> String {
    ctx.node_stack.last().cloned().unwrap_or_default()
}

/// Levels 01, 66 and 77 start a new top-level item whatever came before.
pub(crate) fn is_top_level(level: i64) -> bool {
    matches!(level, 1 | 66 | 77)
}

/// A syntax node's named children, collected so a walk can index them and look ahead. The helper lives once in
/// extract-base (`tree_sitter::named_children`); COBOL reaches it through this name.
pub(crate) use ::extract_base::tree_sitter::named_children;

/// cobol.ts:51-53 `endLineOf`: a syntax node's one-based last line.
pub(crate) fn end_line_of(node: Node, source: &WalkSource<'_>) -> u32 {
    u32::try_from(source.end_position(node).row + 1).unwrap_or(u32::MAX)
}

/// The last line of `item` and of the `later` items up to (not including) the first that closes it: a non-88 item
/// at its level or above, or a top-level one. 88-level conditions extend it; non-items (`None`) are skipped.
pub(crate) fn group_end(item: DataItem, later: &[Option<DataItem>], source: &WalkSource<'_>) -> u32 {
    let mut end = end_line_of(item.node, source);
    for next in later.iter().flatten() {
        if next.level != 88 && (next.level <= item.level || is_top_level(next.level)) {
            break;
        }
        end = end.max(end_line_of(next.node, source));
    }
    end
}
