//! The type a Go embedding names, in a struct or an interface (f2b04c92 languages/go.ts:41-67).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// `Base`, `*Base` (the `*` is a sibling token), `pkg.Base` and `Base[T]` all embed `Base`: the name node, with a
/// qualified type's package left in the source for resolution to read (#2322). None for any other type (a literal,
/// `~T`, a union's term) and for a predeclared type but `error`, an interface with a method.
pub(crate) fn go_embedded_type_name<'tree>(node: Option<Node<'tree>>, source: &WalkSource<'_>) -> Option<Node<'tree>> {
    let node = match node? {
        generic if generic.kind() == "generic_type" => generic.child_by_field_name("type")?,
        other => other,
    };
    match node.kind() {
        "qualified_type" => node.child_by_field_name("name"),
        "type_identifier" => {
            let name = source.node_text(node);
            let predeclared = matches!(
                name,
                "any"
                    | "bool"
                    | "byte"
                    | "comparable"
                    | "complex64"
                    | "complex128"
                    | "error"
                    | "float32"
                    | "float64"
                    | "int"
                    | "int8"
                    | "int16"
                    | "int32"
                    | "int64"
                    | "rune"
                    | "string"
                    | "uint"
                    | "uint8"
                    | "uint16"
                    | "uint32"
                    | "uint64"
                    | "uintptr"
            );
            (name == "error" || !predeclared).then_some(node)
        }
        _ => None,
    }
}
