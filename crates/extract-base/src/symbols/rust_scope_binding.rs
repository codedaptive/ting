//! Direct declarations beat uses in each AST scope; exact lookups never walk outward.

use crate::symbols::{rust_use_binding, RustTypeBinding};
use ::tree_sitter::Node;
use crate::positions::WalkSource;

pub(super) fn rust_scope_binding<'tree>(
    mut scope: Option<Node<'tree>>,
    parts: &[String],
    exact: bool,
    source: &WalkSource<'_>,
) -> Option<(Node<'tree>, RustTypeBinding<'tree>)> {
    let name = parts.first()?;
    while let Some(current) = scope {
        let head = current.named_children(&mut current.walk()).find(|child| {
            let eligible = if parts.len() > 1 {
                child.kind() == "mod_item"
            } else {
                matches!(child.kind(), "struct_item" | "union_item" | "enum_item")
            };
            eligible
                && child
                    .child_by_field_name("name")
                    .is_some_and(|node| source.node_text(node) == name)
        });
        if let Some(head) = head {
            return Some((current, RustTypeBinding::Declaration(head)));
        }
        for child in current
            .named_children(&mut current.walk())
            .filter(|child| child.kind() == "use_declaration")
        {
            if let Some(bound) = child
                .child_by_field_name("argument")
                .and_then(|argument| rust_use_binding(argument, name, source))
            {
                return Some((current, RustTypeBinding::Use(bound)));
            }
        }
        if exact || current.kind() == "source_file" {
            return None;
        }
        scope = current.parent();
    }
    None
}
