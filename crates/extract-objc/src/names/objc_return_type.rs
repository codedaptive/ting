//! A method's declared return type as a bare class name, for the chained static-factory call mechanism (objc.ts
//! `extractObjcReturnType` at 4fdda779).

use ::extract_base::is_js_whitespace;
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// Nullability and ARC qualifiers sit where a return type's first type identifier does (`(nonnull instancetype)`,
/// `(nullable Bar *)`); they are never the type.
const OBJC_TYPE_QUALIFIERS: [&str; 22] = [
    "nonnull",
    "nullable",
    "null_unspecified",
    "null_resettable",
    "_Nonnull",
    "_Nullable",
    "_Null_unspecified",
    "__nonnull",
    "__nullable",
    "const",
    "volatile",
    "strong",
    "weak",
    "copy",
    "assign",
    "retain",
    "oneway",
    "__strong",
    "__weak",
    "__unsafe_unretained",
    "__autoreleasing",
    "__kindof",
];

/// `+ (Bar *)create` returns `Bar`, past any qualifier. `void`, `id`, `instancetype` and primitives give None: for a
/// class-message factory the receiver's type is then the class itself, which resolution handles.
pub fn objc_return_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if !matches!(node.kind(), "method_definition" | "method_declaration") {
        return None;
    }
    let method_type = node.named_children(&mut node.walk()).find(|c| c.kind() == "method_type")?;
    let mut names = Vec::new();
    collect_type_identifiers(method_type, source, &mut names);
    let name = names.into_iter().find(|name| !OBJC_TYPE_QUALIFIERS.contains(&name.as_str()))?;
    (is_identifier(&name) && !matches!(name.as_str(), "void" | "id" | "instancetype")).then_some(name)
}

/// The `type_identifier`s under `node`, in document order.
fn collect_type_identifiers(node: Node, source: &WalkSource<'_>, out: &mut Vec<String>) {
    if node.kind() == "type_identifier" {
        out.push(source.node_text(node).trim_matches(is_js_whitespace).to_string());
    }
    for child in node.named_children(&mut node.walk()) {
        collect_type_identifiers(child, source, out);
    }
}

/// `/^[A-Za-z_]\w*$/`.
fn is_identifier(name: &str) -> bool {
    name.bytes().next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
