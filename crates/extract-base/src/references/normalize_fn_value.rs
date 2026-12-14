//! Only recognized identifier, transparent wrapper and explicit reference shapes normalize.

use crate::references::{normalize_special, FnRefSpec};
use ::tree_sitter::Node;
use crate::positions::WalkSource;

pub fn normalize_fn_value<'t>(
    node: Node<'t>,
    spec: &FnRefSpec,
    source: &WalkSource<'_>,
    depth: usize,
) -> Vec<(String, Node<'t>, bool)> {
    // This bounds wrapper normalization, not traversal of executable code (function-ref.ts).
    if depth > 4 {
        return vec![];
    }
    if spec.ids.contains(&node.kind()) {
        return vec![(source.node_text(node).into(), node, false)];
    }
    if let Some((_, field)) = spec.layers.iter().find(|layer| layer.0 == node.kind()) {
        if node.kind() == "value_argument" {
            let label = node.child_by_field_name("name");
            let value = node
                .child_by_field_name("value")
                .or_else(|| node.named_child(node.named_child_count().saturating_sub(1)));
            if label
                .zip(value)
                .is_some_and(|(label, value)| source.node_text(label).trim() == source.node_text(value).trim())
            {
                return vec![];
            }
        }
        if let Some(field) = field {
            return node
                .child_by_field_name(field)
                .map_or_else(Vec::new, |inner| normalize_fn_value(inner, spec, source, depth + 1));
        }
        let mut cursor = node.walk();
        return node
            .named_children(&mut cursor)
            .flat_map(|n| normalize_fn_value(n, spec, source, depth + 1))
            .collect();
    }
    if let Some((_, field)) = spec.unwrap.iter().find(|wrapper| wrapper.0 == node.kind()) {
        if node.kind() == "pointer_expression" && node.child(0).is_none_or(|n| n.kind() != "&") {
            return vec![];
        }
        let inner = field.map_or_else(|| node.named_child(0), |f| node.child_by_field_name(f));
        let Some(inner) = inner else {
            return vec![];
        };
        if inner.kind() == "qualified_identifier" {
            let name = source.node_text(inner).trim();
            return (!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b':'))
                .then(|| (name.to_string(), inner, false))
                .into_iter()
                .collect();
        }
        return normalize_fn_value(inner, spec, source, depth + 1);
    }
    if spec.special.contains(&node.kind()) {
        return normalize_special(node, source);
    }
    vec![]
}
