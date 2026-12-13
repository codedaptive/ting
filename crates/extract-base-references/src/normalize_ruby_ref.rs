//! Ruby method(:symbol) and lifecycle-hook symbols, never arbitrary bare argument identifiers.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(crate) fn normalize_ruby_ref<'t>(node: Node<'t>, source: &WalkSource<'_>) -> Vec<(String, Node<'t>, bool)> {
    if node.kind() == "call" {
        if node
            .child_by_field_name("method")
            .is_none_or(|n| source.node_text(n) != "method")
        {
            return vec![];
        }
        let Some(args) = node.child_by_field_name("arguments").filter(|a| a.named_child_count() == 1) else {
            return vec![];
        };
        return args
            .named_child(0)
            .filter(|n| n.kind() == "simple_symbol")
            .map(|n| (source.node_text(n).trim_start_matches(':').into(), n, false))
            .into_iter()
            .collect();
    }
    let mut parent = node.parent();
    for _ in 0..4 {
        let Some(current) = parent else {
            break;
        };
        parent = current.parent();
        if current.kind() != "call" {
            continue;
        }
        let Some(method) = current.child_by_field_name("method") else {
            break;
        };
        let name = source.node_text(method);
        let unskipped = name.strip_prefix("skip_").unwrap_or(name);
        let hook = matches!(name, "validate" | "set_callback" | "helper_method" | "rescue_from")
            || ["before_", "after_", "around_"].iter().any(|p| {
                unskipped
                    .strip_prefix(p)
                    .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))
            });
        let symbol = source.node_text(node).trim_start_matches(':');
        if hook
            && symbol
                .as_bytes()
                .first()
                .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
            && symbol
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'?' | b'!'))
        {
            return vec![(format!("this.{symbol}"), node, false)];
        }
        break;
    }
    vec![]
}
