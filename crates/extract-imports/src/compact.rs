//! `compact`: an import path or name as `ImportStatement` reports it, with its whitespace dropped.

use ::tree_sitter::Node;

/// The source text of `node` in `content` with every space, tab and line break removed (SPEC rule 63: spaces and line
/// breaks inside a path or name are dropped). Callers join an alias with `" as "` themselves.
pub(super) fn compact(node: Node, content: &str) -> String {
    content[node.byte_range()]
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}
