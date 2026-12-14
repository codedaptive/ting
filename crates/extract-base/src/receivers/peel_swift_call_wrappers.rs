//! A Swift callee or receiver without its call wrappers (e338c283 tree-sitter.ts:557-565).

use crate::receivers::swift_wrapped_operand;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// Strips `try`, `await`, `unsafe` and prefix operators off `node`, down to the expression they wrap.
pub fn peel_swift_call_wrappers<'tree>(node: Node<'tree>, source: &WalkSource<'_>) -> Node<'tree> {
    let mut cur = node;
    while let Some(inner) = swift_wrapped_operand(cur, source) {
        cur = inner;
    }
    cur
}
