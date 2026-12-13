//! A `@property` is named by the identifier its declarator ends in (objc.ts `extractObjcPropertyName` at 4fdda779).

use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// `@property (copy) NSString *title;` is `title`: from the `struct_declarator`, down each `declarator` field (or
/// the first identifier or pointer declarator) to an identifier. None for any other node or shape.
pub fn objc_property_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if node.kind() != "property_declaration" {
        return None;
    }
    let declaration = node.named_children(&mut node.walk()).find(|c| c.kind() == "struct_declaration")?;
    let mut current = declaration.named_children(&mut declaration.walk()).find(|c| c.kind() == "struct_declarator")?;
    loop {
        let inner = current.child_by_field_name("declarator").or_else(|| {
            current.named_children(&mut current.walk()).find(|c| matches!(c.kind(), "identifier" | "pointer_declarator"))
        })?;
        if inner.kind() == "identifier" {
            return Some(source.node_text(inner).to_string());
        }
        current = inner;
    }
}
