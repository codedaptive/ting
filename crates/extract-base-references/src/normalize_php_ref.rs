//! PHP callable strings need a known HOF; array callables accept $this or a Class::class receiver.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(crate) fn normalize_php_ref<'t>(node: Node<'t>, source: &WalkSource<'_>) -> Vec<(String, Node<'t>, bool)> {
    if node.kind() == "array_creation_expression" {
        if node.named_child_count() != 2 {
            return vec![];
        }
        let Some(receiver) = node.named_child(0).and_then(|n| n.named_child(0)) else {
            return vec![];
        };
        let Some(string) = node.named_child(1).and_then(|n| n.named_child(0)) else {
            return vec![];
        };
        let Some(member) = content(string, *source).filter(|s| identifier(s)) else {
            return vec![];
        };
        let name = if receiver.kind() == "variable_name" && source.node_text(receiver) == "$this" {
            Some(format!("this.{member}"))
        } else if receiver.kind() == "class_constant_access_expression" {
            receiver
                .named_child(0)
                .zip(receiver.named_child(1))
                .filter(|(_, kw)| source.node_text(*kw) == "class")
                .map(|(class, _)| format!("{}::{member}", source.node_text(class)))
        } else {
            None
        };
        return name.map(|n| (n, string, false)).into_iter().collect();
    }
    let mut parent = node.parent();
    let mut callee = None;
    for _ in 0..4 {
        let Some(current) = parent else {
            break;
        };
        match current.kind() {
            "function_call_expression" => {
                callee = current.child_by_field_name("function");
                break;
            }
            "member_call_expression" | "scoped_call_expression" => return vec![],
            _ => parent = current.parent(),
        }
    }
    let Some(callee) = callee else {
        return vec![];
    };
    if !matches!(
        source.node_text(callee),
        "array_map"
            | "array_filter"
            | "array_walk"
            | "array_walk_recursive"
            | "array_reduce"
            | "usort"
            | "uasort"
            | "uksort"
            | "array_udiff"
            | "array_udiff_assoc"
            | "array_uintersect"
            | "array_uintersect_assoc"
            | "call_user_func"
            | "call_user_func_array"
            | "forward_static_call"
            | "forward_static_call_array"
            | "preg_replace_callback"
            | "preg_replace_callback_array"
            | "register_shutdown_function"
            | "register_tick_function"
            | "set_error_handler"
            | "set_exception_handler"
            | "spl_autoload_register"
            | "ob_start"
            | "iterator_apply"
            | "header_register_callback"
            | "is_callable"
    ) {
        return vec![];
    }
    content(node, *source)
        .filter(|s| s.split("::").count() <= 2 && s.split("::").all(identifier))
        .map(|name| (name.into(), node, true))
        .into_iter()
        .collect()
}

fn content<'a>(node: Node, source: WalkSource<'a>) -> Option<&'a str> {
    (0..node.named_child_count())
        .filter_map(|i| node.named_child(i))
        .find(|n| n.kind() == "string_content")
        .map(|n| source.node_text(n).trim())
}

fn identifier(name: &str) -> bool {
    name.as_bytes().first().is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
