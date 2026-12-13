//! The fork's `literalString` (cfscript.ts): a string written out in full.

use ::extract_base::tree_sitter::strip_quotes;
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The text of a `string` node whose every named child is a `string_fragment`, quotes off and trimmed; `None` for
/// any other node, an empty string, or one a `#…#` expression builds at runtime (`"#dir#/x.cfm"`): such a path names
/// no file, and such a name no component, the index can link.
pub(crate) fn literal_string(node: Option<Node>, source: &WalkSource<'_>) -> Option<String> {
    let node = node.filter(|n| n.kind() == "string")?;
    let mut cursor = node.walk();
    if node.named_children(&mut cursor).any(|c| c.kind() != "string_fragment") {
        return None;
    }
    let text = strip_quotes(source.node_text(node)).trim();
    (!text.is_empty()).then(|| text.to_string())
}
