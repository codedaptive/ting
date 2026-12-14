//! VB.NET `New Foo(1)` is a constructor call the grammar parses as an array creation (4fdda779
//! tree-sitter.ts:6637-6653).

use ::shared_model::Language;
use ::tree_sitter::Node;

/// Whether `node` is a VB.NET `array_creation_expression` of a user-defined type with no `{…}` array initializer,
/// which is overwhelmingly a constructor call: an instantiation. Predefined element types (`New Byte(1023)`), array
/// types (`New Foo() {…}`) and brace-initialized forms stay arrays.
pub fn is_vbnet_constructor_shaped_array_creation(node: Node, language: Language) -> bool {
    if language != Language::Vbnet || node.kind() != "array_creation_expression" {
        return false;
    }
    let Some(ty) = node.child_by_field_name("type") else {
        return false;
    };
    let mut cursor = node.walk();
    let initialized = node
        .named_children(&mut cursor)
        .any(|child| child.kind() == "array_initializer");
    !matches!(ty.kind(), "predefined_type" | "array_type") && !initialized
}
