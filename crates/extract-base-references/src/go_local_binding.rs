//! Go local bindings affecting function-reference deduplication; own parameters cover the whole unit.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(crate) fn go_local_binding(unit: Node, name: &str, source: &WalkSource<'_>) -> bool {
    for field in ["receiver", "parameters", "result"] {
        if unit
            .child_by_field_name(field)
            .is_some_and(|list| bound_in_parameters(list, name, source))
        {
            return false;
        }
    }
    let mut stack = vec![unit];
    while let Some(node) = stack.pop() {
        let declares = match node.kind() {
            "short_var_declaration" => Some("left"),
            "type_switch_statement" => Some("alias"),
            "range_clause" | "receive_statement"
                if (0..node.child_count())
                    .filter_map(|i| node.child(i))
                    .any(|n| n.kind() == ":=") =>
            {
                Some("left")
            }
            _ => None,
        };
        if let Some(list) = declares.and_then(|f| node.child_by_field_name(f)) {
            let mut cursor = list.walk();
            if list.named_children(&mut cursor).any(|n| is_name(n, name, source)) {
                return true;
            }
        }
        if matches!(
            node.kind(),
            "var_spec" | "const_spec" | "parameter_declaration" | "variadic_parameter_declaration"
        ) {
            let mut cursor = node.walk();
            if node
                .children_by_field_name("name", &mut cursor)
                .any(|n| is_name(n, name, source))
            {
                return true;
            }
        }
        let mut cursor = node.walk();
        stack.extend(node.named_children(&mut cursor));
    }
    false
}

fn is_name(node: Node, name: &str, source: &WalkSource<'_>) -> bool {
    node.kind() == "identifier" && source.node_text(node) == name
}

fn bound_in_parameters(list: Node, name: &str, source: &WalkSource<'_>) -> bool {
    if list.kind() != "parameter_list" {
        return false;
    }
    let mut cursor = list.walk();
    for parameter in list.named_children(&mut cursor) {
        let mut inner = parameter.walk();
        if parameter
            .children_by_field_name("name", &mut inner)
            .any(|n| is_name(n, name, source))
        {
            return true;
        }
    }
    false
}
