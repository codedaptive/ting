//! Recognize the syntax of a C++ constructor prototype (f2b04c92 languages/c-cpp.ts:2743-2751).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// A typeless `declaration` with a class, struct or union grandparent and a function declarator whose
/// optional name text equals the owner's optional name text. Constructor prototypes can carry defaults even
/// when their bodies are in another file.
pub(crate) fn is_cpp_constructor_declaration(node: Node, source: &WalkSource<'_>) -> bool {
    if node.kind() != "declaration" || node.child_by_field_name("type").is_some() {
        return false;
    }
    let Some(owner) = node
        .parent()
        .and_then(|body| body.parent())
        .filter(|o| matches!(o.kind(), "class_specifier" | "struct_specifier" | "union_specifier"))
    else {
        return false;
    };
    let text = |n: Option<Node>| n.map(|n| source.node_text(n));
    node.child_by_field_name("declarator")
        .filter(|d| d.kind() == "function_declarator")
        .is_some_and(|d| text(d.child_by_field_name("declarator")) == text(owner.child_by_field_name("name")))
}
