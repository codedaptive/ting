//! The single type name an `impl` names as its implementing type (f2b04c92 languages/rust.ts:38-72, #1588).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// `Foo`, `Foo<T>`, `m::Foo` and `&'a mut Foo` name `Foo`. Shapes that name no single type (tuples, `dyn Trait`,
/// pointers, primitives, function types) give None.
pub fn rust_impl_type_name(node: Option<Node>, source: &WalkSource<'_>) -> Option<String> {
    let node = node?;
    match node.kind() {
        "type_identifier" | "identifier" => Some(source.node_text(node).to_string()),
        "generic_type" | "reference_type" => rust_impl_type_name(node.child_by_field_name("type"), source),
        "scoped_type_identifier" | "scoped_identifier" => rust_impl_type_name(node.child_by_field_name("name"), source),
        _ => None,
    }
}
