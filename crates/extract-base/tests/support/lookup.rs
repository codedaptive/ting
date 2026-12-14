use tree_sitter::Node;

pub fn find_text<'t>(node: Node<'t>, kind: &str, text: &str, source: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &source[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk())
        .find_map(|n| find_text(n, kind, text, source))
}
