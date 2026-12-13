//! The parts of a property declaration that run code, for the body walker (4fdda779 tree-sitter.ts:3230-3250).

use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

/// VB.NET writes its `Get` / `Set` blocks, `= initializer` and `As New T` as children of the declaration, so the
/// declaration is walked whole, as its methods are. C# accessor bodies run in source order, before the property's
/// value. Other languages walk none.
pub(crate) fn property_bodies<'tree>(ctx: &ExtractorContext, node: Node<'tree>) -> Vec<Node<'tree>> {
    match ctx.extractor.language() {
        Language::Vbnet => return vec![node],
        Language::Csharp => {}
        _ => return Vec::new(),
    }
    let mut bodies = Vec::new();
    if let Some(accessors) = node.child_by_field_name("accessors") {
        let mut cursor = accessors.walk();
        for accessor in accessors
            .named_children(&mut cursor)
            .filter(|n| n.kind() == "accessor_declaration")
        {
            bodies.extend(accessor.child_by_field_name("body"));
        }
    }
    bodies.extend(node.child_by_field_name("value"));
    bodies
}
