use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The interface name of a `fun interface` misparse (kotlin.ts:377-406 at 4fdda779). In a misparsed
/// `function_declaration` the direct `simple_identifier` is the method's name, so an `ERROR` child's comes first.
pub(super) fn fun_interface_name<'s>(node: Node, source: WalkSource<'s>) -> Option<&'s str> {
    let from_error = (node.kind() == "function_declaration")
        .then(|| {
            node.children(&mut node.walk())
                .filter(|child| child.kind() == "ERROR")
                .find_map(first_identifier)
        })
        .flatten();
    from_error
        .or_else(|| first_identifier(node))
        .map(|id| source.node_text(id))
}

fn first_identifier(node: Node) -> Option<Node> {
    node.children(&mut node.walk()).find(|child| child.kind() == "simple_identifier")
}

/// The `fun interface` misparse (kotlin.ts:153-177 at 4fdda779, isFunInterfaceNode): an anonymous `fun` token and
/// a `user_type` named `interface`, directly or inside an `ERROR` child (pattern 2b).
pub(super) fn is_fun_interface_node(node: Node, source: &WalkSource<'_>) -> bool {
    let mut has_fun = false;
    let mut has_interface_type = false;
    for child in node.children(&mut node.walk()) {
        has_fun |= child.kind() == "fun" && !child.is_named();
        has_interface_type |= names_interface(child, source)
            || (child.kind() == "ERROR" && child.children(&mut child.walk()).any(|gc| names_interface(gc, source)));
    }
    has_fun && has_interface_type
}

fn names_interface(node: Node, source: &WalkSource<'_>) -> bool {
    node.kind() == "user_type"
        && node
            .named_children(&mut node.walk())
            .find(|child| child.kind() == "type_identifier")
            .is_some_and(|id| source.node_text(id) == "interface")
}

/// An `ERROR` node that is a class body, starting with `{` (kotlin.ts:367-373, 449-455 at 4fdda779): a nested
/// `fun interface` makes the parent's body misparse this way, holding the parent's methods.
pub(super) fn is_error_class_body(node: Node) -> bool {
    node.kind() == "ERROR" && node.child(0).is_some_and(|first| first.kind() == "{")
}
