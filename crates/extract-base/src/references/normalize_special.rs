//! Explicit reference forms retain the selected member, symbol or string's position.

use crate::references::{normalize_member_ref, normalize_php_ref, normalize_ruby_ref};
use ::tree_sitter::Node;
use crate::positions::WalkSource;

pub(crate) fn normalize_special<'t>(node: Node<'t>, source: &WalkSource<'_>) -> Vec<(String, Node<'t>, bool)> {
    let text = source.node_text(node);
    let found = match node.kind() {
        "member_expression" | "member_access_expression" | "attribute" => return normalize_member_ref(node, source),
        "method_reference" => {
            let mut cursor = node.walk();
            let member = node.named_children(&mut cursor).filter(|n| n.kind() == "identifier").last();
            member.and_then(|member| {
                let name = source.node_text(member);
                if text.starts_with("this::") || text.starts_with("super::") {
                    return Some((format!("this.{name}"), member, false));
                }
                let receiver = text.split("::").next().unwrap_or("").trim();
                (receiver.as_bytes().first().is_some_and(u8::is_ascii_uppercase) && name != "new")
                    .then(|| (format!("{receiver}::{name}"), member, false))
            })
        }
        "callable_reference" => {
            let mut cursor = node.walk();
            let children: Vec<_> = node.named_children(&mut cursor).collect();
            let receiver = children.iter().find(|n| n.kind() == "type_identifier");
            children.iter().rfind(|n| n.kind() == "simple_identifier").and_then(|member| {
                let name = source.node_text(*member);
                match receiver {
                    None => Some((name.into(), *member, false)),
                    Some(receiver) if source.node_text(*receiver).starts_with(|c: char| c.is_ascii_uppercase()) => {
                        Some((format!("{}::{name}", source.node_text(*receiver)), *member, false))
                    }
                    _ => None,
                }
            })
        }
        "navigation_expression" if text.starts_with("this::") => (0..node.named_child_count())
            .filter_map(|i| node.named_child(i))
            .find(|n| n.kind() == "navigation_suffix")
            .and_then(|n| n.named_child(n.named_child_count().saturating_sub(1)))
            .map(|member| (format!("this.{}", source.node_text(member)), member, false)),
        "selector_expression" => {
            if node.child_by_field_name("field").is_some() {
                return normalize_member_ref(node, source);
            }
            let Some(inner) = node.named_child(0) else {
                return vec![];
            };
            let member = last_identifier(node).unwrap_or(inner);
            Some((source.node_text(member).trim().into(), member, false))
        }
        "encapsed_string" | "string" | "array_creation_expression" => return normalize_php_ref(node, source),
        "call" | "simple_symbol" => return normalize_ruby_ref(node, source),
        _ => None,
    };
    found.into_iter().collect()
}

fn last_identifier(node: Node) -> Option<Node> {
    stack_guard!();
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter_map(|n| last_identifier(n).or_else(|| matches!(n.kind(), "identifier" | "simple_identifier").then_some(n)))
        .last()
}
