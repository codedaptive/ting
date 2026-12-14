//! A Swift receiver's text from its innermost wrapped operand on (f2b04c92 tree-sitter.ts:601-615).

use crate::receivers::swift_wrapped_operand;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// The wrappers sit on a chain's left edge, so `!Settings.Defaults` reads `Settings.Defaults` and
/// `try! Foo.make().bar` reads `Foo.make().bar`: the text starts at the last wrapped operand met walking down the
/// chain's first children.
pub(crate) fn swift_unwrapped_text<'s>(node: Node, source: WalkSource<'s>) -> &'s str {
    let mut start = source.start_byte(node);
    let mut cur = Some(node);
    while let Some(link) = cur {
        cur = match swift_wrapped_operand(link, &source) {
            Some(inner) => {
                start = source.start_byte(inner);
                Some(inner)
            }
            None if matches!(link.kind(), "navigation_expression" | "call_expression") => link.named_child(0),
            None => None,
        };
    }
    &source.text[start..source.end_byte(node)]
}
