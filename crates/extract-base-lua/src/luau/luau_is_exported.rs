//! isExported, fork 4fdda779 languages/luau.ts:23.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// Only an `export type` is exported: the node's own text starts with `export `.
pub(crate) fn luau_is_exported(node: Node, source: &WalkSource<'_>) -> bool {
    source.as_bytes()[source.start_byte(node)..].starts_with(b"export ")
}
