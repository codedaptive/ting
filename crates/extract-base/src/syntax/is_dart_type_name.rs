//! Whether a Dart type name is one a reference should point at (f2b04c92 languages/dart.ts:6-20).

use crate::syntax::is_builtin_type;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// Dart writes types in UpperCamelCase (`_Private`, `$Generated` too), so a lowercase name is a built-in or error
/// recovery's guess. The import prefix of `p.Foo` names a library, and the class of a `new` / `const` constructor
/// call is linked by the call.
pub fn is_dart_type_name(node: Node, source: &WalkSource<'_>) -> bool {
    let text = source.node_text(node);
    if !text
        .trim_start_matches(['_', '$'])
        .starts_with(|c: char| c.is_ascii_uppercase())
        || is_builtin_type(text)
    {
        return false;
    }
    if node.next_sibling().is_some_and(|n| n.kind() == ".") {
        return false;
    }
    node.parent()
        .is_none_or(|p| !matches!(p.kind(), "new_expression" | "const_object_expression"))
}
