//! Binding census for value-shadow pruning (f2b04c92 tree-sitter.ts:1364-1437).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use std::collections::VecDeque;

pub fn binding_names<'a>(node: Node, source: WalkSource<'a>) -> Vec<&'a str> {
    let mut cursor = node.walk();
    let nodes: Vec<_> = match node.kind() {
        "variable_declarator" | "const_spec" | "var_spec" => node.named_child(0).into_iter().collect(),
        "const_item" | "static_item" | "declConst" | "declVar" => node.child_by_field_name("name").into_iter().collect(),
        "let_declaration" | "short_var_declaration" | "assignment" => {
            let left = node
                .child_by_field_name("left")
                .or_else(|| node.child_by_field_name("pattern"))
                .or_else(|| node.named_child(0));
            match left {
                Some(n) if n.kind() == "identifier" => vec![n],
                Some(n) => {
                    let mut c = n.walk();
                    n.named_children(&mut c).collect()
                }
                None => vec![],
            }
        }
        "init_declarator" => c_identifier(node).into_iter().collect(),
        "val_definition" | "var_definition" => node.child_by_field_name("pattern").into_iter().collect(),
        "static_final_declaration" | "initialized_identifier" | "initialized_variable_definition" => node
            .named_children(&mut cursor)
            .find(|n| n.kind() == "identifier")
            .into_iter()
            .collect(),
        "property_declaration" => {
            let children: Vec<_> = node.named_children(&mut cursor).collect();
            let declaration = children.iter().find(|n| n.kind() == "variable_declaration");
            let identifier = if let Some(declaration) = declaration {
                (0..declaration.named_child_count())
                    .filter_map(|i| declaration.named_child(i))
                    .find(|n| n.kind() == "simple_identifier")
            } else {
                let pattern = node.child_by_field_name("name").or_else(|| {
                    children
                        .iter()
                        .find(|n| matches!(n.kind(), "value_binding_pattern" | "pattern"))
                        .copied()
                });
                first_simple(pattern)
            };
            identifier.into_iter().collect()
        }
        _ => vec![],
    };
    nodes
        .into_iter()
        .filter(|n| matches!(n.kind(), "identifier" | "simple_identifier"))
        .map(|n| source.node_text(n))
        .collect()
}

// The kernel's c_declarator_identifier and first_simple_identifier are private.
// These bounded searches port the pinned source's declarator and Swift pattern semantics.
fn c_identifier(mut node: Node) -> Option<Node> {
    for _ in 0..12 {
        match node.kind() {
            "identifier" => return Some(node),
            "init_declarator" | "pointer_declarator" | "array_declarator" | "parenthesized_declarator" => {
                node = node.child_by_field_name("declarator")?
            }
            _ => return None,
        }
    }
    None
}

fn first_simple(node: Option<Node>) -> Option<Node> {
    let mut queue: VecDeque<_> = node.into_iter().collect();
    for _ in 0..40 {
        let node = queue.pop_front()?;
        if node.kind() == "simple_identifier" {
            return Some(node);
        }
        let mut cursor = node.walk();
        queue.extend(node.named_children(&mut cursor));
    }
    None
}
