//! The fork's `node.namedChildren.find((c) => c?.type === kind)`, used for the HCL child lookups by kind.

use ::tree_sitter::Node;

pub fn named_child_of_kind<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    let mut cursor = node.walk();
    // Bound before returning: as a tail expression the iterator would outlive the cursor it borrows (edition 2021).
    let found = node.named_children(&mut cursor).find(|c| c.kind() == kind);
    found
}
