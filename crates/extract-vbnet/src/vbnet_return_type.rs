//! A VB.NET method's declared return type, as the bare class name a chained `Foo.Create().Bar()` is called on
//! (languages/vbnet.ts:25-44, extractVbnetReturnType).

use ::extract_base::tree_sitter::strip_vb_type_args;
use ::extract_base::is_js_whitespace;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// The type of the method's `as_clause` (`Function Foo() As Bar`): nullable `?` dropped, generics `List(Of Foo)`
/// unwrapped to `List`, a dotted `Ns.Foo` reduced to `Foo`. Predefined types, arrays, a Sub (no `as_clause`) and
/// anything not a plain identifier give none.
pub(crate) fn vbnet_return_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut cursor = node.walk();
    let as_clause = node.named_children(&mut cursor).find(|c| c.kind() == "as_clause")?;
    let ty = as_clause
        .child_by_field_name("declared_type")
        .filter(|t| !matches!(t.kind(), "predefined_type" | "array_type"))?;
    let written = source.node_text(ty).trim_matches(is_js_whitespace).trim_end_matches('?');
    let unwrapped = strip_vb_type_args(written);
    let last = unwrapped.rsplit('.').next()?.trim_matches(is_js_whitespace);
    let identifier = last.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && last.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    identifier.then(|| last.to_string())
}
