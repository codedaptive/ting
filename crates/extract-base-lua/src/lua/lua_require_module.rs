//! requireModule and findDescendant, fork 4fdda779 languages/lua.ts:9-17 and 28-60.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use extract_base_syntax::is_js_whitespace;
use std::collections::VecDeque;

/// The module a `require(...)` call loads; None when `call` is not a call of the bare global `require`. A string
/// argument gives its contents (`require("net.http")`, `require "x"`, `require [[x]]`); a Roblox instance path gives
/// its trailing field (`require(script.Parent.Signal)` is `Signal`).
pub(crate) fn lua_require_module(call: Node, source: &WalkSource<'_>) -> Option<String> {
    let text = |n: Node| source.node_text(n);
    let name = call.child_by_field_name("name").filter(|n| n.kind() == "identifier")?;
    if text(name) != "require" {
        return None;
    }
    let args = call.child_by_field_name("arguments")?;
    if let Some(content) = find_descendant(args, "string_content") {
        return non_empty(js_trim(text(content)));
    }
    if let Some(module) = find_descendant(args, "string").and_then(|s| non_empty(unquoted(js_trim(text(s))))) {
        return Some(module);
    }
    let index = find_descendant(args, "dot_index_expression").or_else(|| find_descendant(args, "method_index_expression"))?;
    let field = index
        .child_by_field_name("field")
        .or_else(|| index.child_by_field_name("method"))?;
    non_empty(js_trim(text(field)))
}

/// The first named descendant of `kind`, breadth-first over named children.
fn find_descendant<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    let mut queue: VecDeque<Node> = node.named_children(&mut node.walk()).collect();
    while let Some(n) = queue.pop_front() {
        if n.kind() == kind {
            return Some(n);
        }
        queue.extend(n.named_children(&mut n.walk()));
    }
    None
}

/// The fork's `.replace(/^\[\[/, '').replace(/\]\]$/, '').replace(/^["']/, '').replace(/["']$/, '')`.
fn unquoted(text: &str) -> &str {
    let text = text.strip_prefix("[[").unwrap_or(text);
    let text = text.strip_suffix("]]").unwrap_or(text);
    let text = text.strip_prefix(['"', '\'']).unwrap_or(text);
    text.strip_suffix(['"', '\'']).unwrap_or(text)
}

/// JavaScript's `trim`.
fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}

/// The fork's `text || null`.
fn non_empty(text: &str) -> Option<String> {
    Some(text).filter(|t| !t.is_empty()).map(str::to_string)
}
