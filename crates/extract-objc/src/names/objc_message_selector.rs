//! The selector a message sends (tree-sitter.ts `extractCall`'s `message_expression` branch at 4fdda779).

use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The message's `method` keywords, each followed by `:` when the message has a `:` token: `[obj a:1 b:2]` sends
/// `a:b:`, `[c storeImage:k]` sends `storeImage:`, and `[c reset]`, with no `:`, sends its first keyword, `reset`.
/// None when the message has no keyword.
pub fn objc_message_selector(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let keywords: Vec<&str> = node.children_by_field_name("method", &mut node.walk()).map(|k| source.node_text(k)).collect();
    let first = keywords.first()?;
    if !node.children(&mut node.walk()).any(|c| c.kind() == ":") {
        return Some((*first).to_string());
    }
    Some(keywords.iter().map(|keyword| format!("{keyword}:")).collect())
}
