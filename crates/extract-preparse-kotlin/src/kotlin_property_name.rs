//! A property's name node, `property_declaration > variable_declaration > simple_identifier`
//! (kotlin.ts:106-107, 287-288 at 4fdda779). A destructuring declaration has none.

use ::tree_sitter::Node;

pub(super) fn kotlin_property_name(node: Node) -> Option<Node> {
    let declaration = node
        .named_children(&mut node.walk())
        .find(|child| child.kind() == "variable_declaration")?;
    declaration
        .named_children(&mut declaration.walk())
        .find(|child| child.kind() == "simple_identifier")
}
