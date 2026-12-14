//! The identifier a JS/TS string literal spells (f2b04c92 tree-sitter.ts:707-716).

use crate::receivers::is_js_member_chain;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// `'svc'` or `"getItems"` give the text between the quotes. None for anything else, including a string with an
/// escape or a character no identifier can hold.
pub fn quoted_identifier(node: Option<Node>, source: &WalkSource<'_>) -> Option<String> {
    let node = node.filter(|n| n.kind() == "string")?;
    let text = source.node_text(node);
    let quote = text.chars().next().filter(|q| matches!(q, '\'' | '"'))?;
    let inner = text.strip_prefix(quote)?.strip_suffix(quote)?;
    (!inner.contains('.') && is_js_member_chain(inner, 0)).then(|| inner.to_string())
}
