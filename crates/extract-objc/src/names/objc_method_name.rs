//! A method is named by its selector (objc.ts `extractObjcMethodName` at 4fdda779).

use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// `greet` for a method with no parameters, `doThing:` or `doThing:with:` for one with parameters: each keyword
/// identifier then `:`. None for any other node, or a method with no identifier.
pub fn objc_method_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if !matches!(node.kind(), "method_definition" | "method_declaration") {
        return None;
    }
    let named: Vec<Node> = node.named_children(&mut node.walk()).collect();
    let keywords: Vec<&str> = named.iter().filter(|c| c.kind() == "identifier").map(|c| source.node_text(*c)).collect();
    let first = keywords.first()?;
    if !named.iter().any(|c| c.kind() == "method_parameter") {
        return Some((*first).to_string());
    }
    Some(keywords.iter().map(|keyword| format!("{keyword}:")).collect())
}
