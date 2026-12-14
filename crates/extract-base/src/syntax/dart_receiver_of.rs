//! dartReceiverOf, fork 4fdda779 languages/dart.ts:165-178.

use crate::syntax::dart_prev_named;
use ::tree_sitter::Node;

/// The receiver of a Dart member access `selector`: the node in front of it past comments, or the end of an arrow
/// body when the grammar ended the arrow in front of a generic call (`(ref) => ref.watch<int>(p)` comes out as
/// `((ref) => ref).watch<int>(p)`; Dart writes a member access on the arrow itself in parentheses).
pub fn dart_receiver_of(selector: Node) -> Option<Node> {
    let prev = dart_prev_named(selector);
    let body = prev
        .filter(|p| p.kind() == "function_expression")
        .and_then(|p| p.named_child(p.named_child_count().checked_sub(1)?))
        .filter(|b| b.kind() == "function_expression_body");
    match body {
        Some(body) => body.named_child(body.named_child_count().checked_sub(1)?),
        None => prev,
    }
}
