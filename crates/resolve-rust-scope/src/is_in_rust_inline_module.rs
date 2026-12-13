//! `is_in_rust_inline_module`: is a candidate declared directly in an inline module of a name?

use resolve_rust_roots::rust_node_offset;
use resolve_rust_uses::rust_block_at;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;
use shared_model::Node;

/// Whether `candidate` is declared directly in an inline `mod <name> { … }` of its own file (the fork's
/// `isInRustInlineModule`): the only way a path through `name` reaches it, since an inline module adds nothing to its
/// items' qualified names. A file whose braces don't all close says nothing: false.
pub(crate) fn is_in_rust_inline_module(candidate: &Node, name: &str, cx: RustCx) -> bool {
    let layout = rust_uses_of(&candidate.file_path, cx);
    if !layout.balanced {
        return false;
    }
    let at = rust_node_offset(candidate, &layout.line_starts, cx);
    rust_block_at(&layout.blocks, at).is_some_and(|i| layout.blocks[i].name == name)
}
