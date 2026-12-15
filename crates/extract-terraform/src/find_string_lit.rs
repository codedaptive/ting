//! The first `string_lit` under an expression in the fork's breadth-first order (`source = "./modules/x"`).

use ::std::collections::VecDeque;
use ::tree_sitter::Node;

pub(crate) fn find_string_lit(expr: Node) -> Option<Node> {
    let mut queue = VecDeque::from([expr]);
    while let Some(node) = queue.pop_front() {
        if node.kind() == "string_lit" {
            return Some(node);
        }
        let mut cursor = node.walk();
        queue.extend(node.named_children(&mut cursor));
    }
    None
}
