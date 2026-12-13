//! What a VB.NET `.Member` is read through (4fdda779 tree-sitter.ts:7051-7069, vbWithTarget).

use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The expression of the `With` block `node` is in (a nested block's own `With .Inner` is read through the block
/// around it), or the object an initializer sets up (`New T With {.X = 1}`). None in an anonymous type's
/// `New With {.X = 1}`, which declares X, and outside both.
pub(crate) fn vb_with_target<'tree>(node: Node<'tree>, source: &WalkSource<'_>) -> Option<Node<'tree>> {
    let mut child = node;
    let mut parent = node.parent();
    while let Some(p) = parent {
        match p.kind() {
            "with_statement" => {
                let expression = p.child_by_field_name("expression");
                if !expression.is_some_and(|e| source.byte_range(e) == source.byte_range(child)) {
                    return expression;
                }
            }
            "object_initializer" => return p.parent().filter(|c| c.kind() == "object_creation_expression"),
            "anonymous_object_creation_expression" => return None,
            _ => {}
        }
        child = p;
        parent = p.parent();
    }
    None
}
